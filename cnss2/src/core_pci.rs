// ===========================================================================
// LAYER 1: Module Core Logic — pci
// Source: qcom/opensource/wlan/platform/cnss2/pci.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_cnss2_t3_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cnss_driver_registered: bool = false;
    pub static mut pci_link_down_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut pci_reg_window_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut time_sync_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static cnss_mhi_channels: [mhi_channel_config; 10] = unsafe { { let mut __init: [mhi_channel_config; 10] = core::mem::zeroed();
__init[0].num = (0 as u32);
__init[0].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[0].num_elements = (((32 as i32)) as u32);
__init[0].event_ring = (((1 as i32)) as u32);
__init[0].dir = (((1 as i32)) as u32);
__init[0].ee_mask = (((4 as i32)) as u32);
__init[0].pollcfg = (0 as u32);
__init[0].doorbell = (((2 as i32)) as u32);
__init[0].lpm_notify = ((0 as i32)) != 0;
__init[0].offload_channel = ((0 as i32)) != 0;
__init[0].doorbell_mode_switch = ((0 as i32)) != 0;
__init[1].num = (((1 as i32)) as u32);
__init[1].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[1].num_elements = (((32 as i32)) as u32);
__init[1].event_ring = (((1 as i32)) as u32);
__init[1].dir = (((2 as i32)) as u32);
__init[1].ee_mask = (((4 as i32)) as u32);
__init[1].pollcfg = (0 as u32);
__init[1].doorbell = (((2 as i32)) as u32);
__init[1].lpm_notify = ((0 as i32)) != 0;
__init[1].offload_channel = ((0 as i32)) != 0;
__init[1].doorbell_mode_switch = ((0 as i32)) != 0;
__init[2].num = (((4 as i32)) as u32);
__init[2].name = ((b"DIAG\0".as_ptr()) as *mut u8);
__init[2].num_elements = (((64 as i32)) as u32);
__init[2].event_ring = (((1 as i32)) as u32);
__init[2].dir = (((1 as i32)) as u32);
__init[2].ee_mask = (((4 as i32)) as u32);
__init[2].pollcfg = (0 as u32);
__init[2].doorbell = (((2 as i32)) as u32);
__init[2].lpm_notify = ((0 as i32)) != 0;
__init[2].offload_channel = ((0 as i32)) != 0;
__init[2].doorbell_mode_switch = ((0 as i32)) != 0;
__init[3].num = (((5 as i32)) as u32);
__init[3].name = ((b"DIAG\0".as_ptr()) as *mut u8);
__init[3].num_elements = (((64 as i32)) as u32);
__init[3].event_ring = (((1 as i32)) as u32);
__init[3].dir = (((2 as i32)) as u32);
__init[3].ee_mask = (((4 as i32)) as u32);
__init[3].pollcfg = (0 as u32);
__init[3].doorbell = (((2 as i32)) as u32);
__init[3].lpm_notify = ((0 as i32)) != 0;
__init[3].offload_channel = ((0 as i32)) != 0;
__init[3].doorbell_mode_switch = ((0 as i32)) != 0;
__init[4].num = (((20 as i32)) as u32);
__init[4].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[4].num_elements = (((64 as i32)) as u32);
__init[4].event_ring = (((1 as i32)) as u32);
__init[4].dir = (((1 as i32)) as u32);
__init[4].ee_mask = (((4 as i32)) as u32);
__init[4].pollcfg = (0 as u32);
__init[4].doorbell = (((2 as i32)) as u32);
__init[4].lpm_notify = ((0 as i32)) != 0;
__init[4].offload_channel = ((0 as i32)) != 0;
__init[4].doorbell_mode_switch = ((0 as i32)) != 0;
__init[5].num = (((21 as i32)) as u32);
__init[5].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[5].num_elements = (((64 as i32)) as u32);
__init[5].event_ring = (((1 as i32)) as u32);
__init[5].dir = (((2 as i32)) as u32);
__init[5].ee_mask = (((4 as i32)) as u32);
__init[5].pollcfg = (0 as u32);
__init[5].doorbell = (((2 as i32)) as u32);
__init[5].lpm_notify = ((0 as i32)) != 0;
__init[5].offload_channel = ((0 as i32)) != 0;
__init[5].doorbell_mode_switch = ((0 as i32)) != 0;
__init[6].num = (((50 as i32)) as u32);
__init[6].name = ((b"ADSP_0\0".as_ptr()) as *mut u8);
__init[6].num_elements = (((64 as i32)) as u32);
__init[6].event_ring = (((3 as i32)) as u32);
__init[6].dir = (0 as u32);
__init[6].ee_mask = (((4 as i32)) as u32);
__init[6].pollcfg = (0 as u32);
__init[6].doorbell = (((2 as i32)) as u32);
__init[6].lpm_notify = ((0 as i32)) != 0;
__init[6].offload_channel = ((1 as i32)) != 0;
__init[6].doorbell_mode_switch = ((0 as i32)) != 0;
__init[7].num = (((51 as i32)) as u32);
__init[7].name = ((b"ADSP_1\0".as_ptr()) as *mut u8);
__init[7].num_elements = (((64 as i32)) as u32);
__init[7].event_ring = (((3 as i32)) as u32);
__init[7].dir = (0 as u32);
__init[7].ee_mask = (((4 as i32)) as u32);
__init[7].pollcfg = (0 as u32);
__init[7].doorbell = (((2 as i32)) as u32);
__init[7].lpm_notify = ((0 as i32)) != 0;
__init[7].offload_channel = ((1 as i32)) != 0;
__init[7].doorbell_mode_switch = ((0 as i32)) != 0;
__init[8].num = (((70 as i32)) as u32);
__init[8].name = ((b"ADSP_2\0".as_ptr()) as *mut u8);
__init[8].num_elements = (((64 as i32)) as u32);
__init[8].event_ring = (((3 as i32)) as u32);
__init[8].dir = (0 as u32);
__init[8].ee_mask = (((4 as i32)) as u32);
__init[8].pollcfg = (0 as u32);
__init[8].doorbell = (((2 as i32)) as u32);
__init[8].lpm_notify = ((0 as i32)) != 0;
__init[8].offload_channel = ((1 as i32)) != 0;
__init[8].doorbell_mode_switch = ((0 as i32)) != 0;
__init[9].num = (((71 as i32)) as u32);
__init[9].name = ((b"ADSP_3\0".as_ptr()) as *mut u8);
__init[9].num_elements = (((64 as i32)) as u32);
__init[9].event_ring = (((3 as i32)) as u32);
__init[9].dir = (0 as u32);
__init[9].ee_mask = (((4 as i32)) as u32);
__init[9].pollcfg = (0 as u32);
__init[9].doorbell = (((2 as i32)) as u32);
__init[9].lpm_notify = ((0 as i32)) != 0;
__init[9].offload_channel = ((1 as i32)) != 0;
__init[9].doorbell_mode_switch = ((0 as i32)) != 0;
__init } };
    pub static cnss_mhi_channels_no_diag: [mhi_channel_config; 8] = unsafe { { let mut __init: [mhi_channel_config; 8] = core::mem::zeroed();
__init[0].num = (0 as u32);
__init[0].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[0].num_elements = (((32 as i32)) as u32);
__init[0].event_ring = (((1 as i32)) as u32);
__init[0].dir = (((1 as i32)) as u32);
__init[0].ee_mask = (((4 as i32)) as u32);
__init[0].pollcfg = (0 as u32);
__init[0].doorbell = (((2 as i32)) as u32);
__init[0].lpm_notify = ((0 as i32)) != 0;
__init[0].offload_channel = ((0 as i32)) != 0;
__init[0].doorbell_mode_switch = ((0 as i32)) != 0;
__init[1].num = (((1 as i32)) as u32);
__init[1].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[1].num_elements = (((32 as i32)) as u32);
__init[1].event_ring = (((1 as i32)) as u32);
__init[1].dir = (((2 as i32)) as u32);
__init[1].ee_mask = (((4 as i32)) as u32);
__init[1].pollcfg = (0 as u32);
__init[1].doorbell = (((2 as i32)) as u32);
__init[1].lpm_notify = ((0 as i32)) != 0;
__init[1].offload_channel = ((0 as i32)) != 0;
__init[1].doorbell_mode_switch = ((0 as i32)) != 0;
__init[2].num = (((20 as i32)) as u32);
__init[2].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[2].num_elements = (((64 as i32)) as u32);
__init[2].event_ring = (((1 as i32)) as u32);
__init[2].dir = (((1 as i32)) as u32);
__init[2].ee_mask = (((4 as i32)) as u32);
__init[2].pollcfg = (0 as u32);
__init[2].doorbell = (((2 as i32)) as u32);
__init[2].lpm_notify = ((0 as i32)) != 0;
__init[2].offload_channel = ((0 as i32)) != 0;
__init[2].doorbell_mode_switch = ((0 as i32)) != 0;
__init[3].num = (((21 as i32)) as u32);
__init[3].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[3].num_elements = (((64 as i32)) as u32);
__init[3].event_ring = (((1 as i32)) as u32);
__init[3].dir = (((2 as i32)) as u32);
__init[3].ee_mask = (((4 as i32)) as u32);
__init[3].pollcfg = (0 as u32);
__init[3].doorbell = (((2 as i32)) as u32);
__init[3].lpm_notify = ((0 as i32)) != 0;
__init[3].offload_channel = ((0 as i32)) != 0;
__init[3].doorbell_mode_switch = ((0 as i32)) != 0;
__init[4].num = (((50 as i32)) as u32);
__init[4].name = ((b"ADSP_0\0".as_ptr()) as *mut u8);
__init[4].num_elements = (((64 as i32)) as u32);
__init[4].event_ring = (((3 as i32)) as u32);
__init[4].dir = (0 as u32);
__init[4].ee_mask = (((4 as i32)) as u32);
__init[4].pollcfg = (0 as u32);
__init[4].doorbell = (((2 as i32)) as u32);
__init[4].lpm_notify = ((0 as i32)) != 0;
__init[4].offload_channel = ((1 as i32)) != 0;
__init[4].doorbell_mode_switch = ((0 as i32)) != 0;
__init[5].num = (((51 as i32)) as u32);
__init[5].name = ((b"ADSP_1\0".as_ptr()) as *mut u8);
__init[5].num_elements = (((64 as i32)) as u32);
__init[5].event_ring = (((3 as i32)) as u32);
__init[5].dir = (0 as u32);
__init[5].ee_mask = (((4 as i32)) as u32);
__init[5].pollcfg = (0 as u32);
__init[5].doorbell = (((2 as i32)) as u32);
__init[5].lpm_notify = ((0 as i32)) != 0;
__init[5].offload_channel = ((1 as i32)) != 0;
__init[5].doorbell_mode_switch = ((0 as i32)) != 0;
__init[6].num = (((70 as i32)) as u32);
__init[6].name = ((b"ADSP_2\0".as_ptr()) as *mut u8);
__init[6].num_elements = (((64 as i32)) as u32);
__init[6].event_ring = (((3 as i32)) as u32);
__init[6].dir = (0 as u32);
__init[6].ee_mask = (((4 as i32)) as u32);
__init[6].pollcfg = (0 as u32);
__init[6].doorbell = (((2 as i32)) as u32);
__init[6].lpm_notify = ((0 as i32)) != 0;
__init[6].offload_channel = ((1 as i32)) != 0;
__init[6].doorbell_mode_switch = ((0 as i32)) != 0;
__init[7].num = (((71 as i32)) as u32);
__init[7].name = ((b"ADSP_3\0".as_ptr()) as *mut u8);
__init[7].num_elements = (((64 as i32)) as u32);
__init[7].event_ring = (((3 as i32)) as u32);
__init[7].dir = (0 as u32);
__init[7].ee_mask = (((4 as i32)) as u32);
__init[7].pollcfg = (0 as u32);
__init[7].doorbell = (((2 as i32)) as u32);
__init[7].lpm_notify = ((0 as i32)) != 0;
__init[7].offload_channel = ((1 as i32)) != 0;
__init[7].doorbell_mode_switch = ((0 as i32)) != 0;
__init } };
    pub static cnss_mhi_channels_genoa: [mhi_channel_config; 6] = unsafe { { let mut __init: [mhi_channel_config; 6] = core::mem::zeroed();
__init[0].num = (0 as u32);
__init[0].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[0].num_elements = (((32 as i32)) as u32);
__init[0].event_ring = (((1 as i32)) as u32);
__init[0].dir = (((1 as i32)) as u32);
__init[0].ee_mask = (((4 as i32)) as u32);
__init[0].pollcfg = (0 as u32);
__init[0].doorbell = (((2 as i32)) as u32);
__init[0].lpm_notify = ((0 as i32)) != 0;
__init[0].offload_channel = ((0 as i32)) != 0;
__init[0].doorbell_mode_switch = ((0 as i32)) != 0;
__init[1].num = (((1 as i32)) as u32);
__init[1].name = ((b"LOOPBACK\0".as_ptr()) as *mut u8);
__init[1].num_elements = (((32 as i32)) as u32);
__init[1].event_ring = (((1 as i32)) as u32);
__init[1].dir = (((2 as i32)) as u32);
__init[1].ee_mask = (((4 as i32)) as u32);
__init[1].pollcfg = (0 as u32);
__init[1].doorbell = (((2 as i32)) as u32);
__init[1].lpm_notify = ((0 as i32)) != 0;
__init[1].offload_channel = ((0 as i32)) != 0;
__init[1].doorbell_mode_switch = ((0 as i32)) != 0;
__init[2].num = (((4 as i32)) as u32);
__init[2].name = ((b"DIAG\0".as_ptr()) as *mut u8);
__init[2].num_elements = (((64 as i32)) as u32);
__init[2].event_ring = (((1 as i32)) as u32);
__init[2].dir = (((1 as i32)) as u32);
__init[2].ee_mask = (((4 as i32)) as u32);
__init[2].pollcfg = (0 as u32);
__init[2].doorbell = (((2 as i32)) as u32);
__init[2].lpm_notify = ((0 as i32)) != 0;
__init[2].offload_channel = ((0 as i32)) != 0;
__init[2].doorbell_mode_switch = ((0 as i32)) != 0;
__init[3].num = (((5 as i32)) as u32);
__init[3].name = ((b"DIAG\0".as_ptr()) as *mut u8);
__init[3].num_elements = (((64 as i32)) as u32);
__init[3].event_ring = (((1 as i32)) as u32);
__init[3].dir = (((2 as i32)) as u32);
__init[3].ee_mask = (((4 as i32)) as u32);
__init[3].pollcfg = (0 as u32);
__init[3].doorbell = (((2 as i32)) as u32);
__init[3].lpm_notify = ((0 as i32)) != 0;
__init[3].offload_channel = ((0 as i32)) != 0;
__init[3].doorbell_mode_switch = ((0 as i32)) != 0;
__init[4].num = (((16 as i32)) as u32);
__init[4].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[4].num_elements = (((64 as i32)) as u32);
__init[4].event_ring = (((1 as i32)) as u32);
__init[4].dir = (((1 as i32)) as u32);
__init[4].ee_mask = (((4 as i32)) as u32);
__init[4].pollcfg = (0 as u32);
__init[4].doorbell = (((2 as i32)) as u32);
__init[4].lpm_notify = ((0 as i32)) != 0;
__init[4].offload_channel = ((0 as i32)) != 0;
__init[4].doorbell_mode_switch = ((0 as i32)) != 0;
__init[5].num = (((17 as i32)) as u32);
__init[5].name = ((b"IPCR\0".as_ptr()) as *mut u8);
__init[5].num_elements = (((64 as i32)) as u32);
__init[5].event_ring = (((1 as i32)) as u32);
__init[5].dir = (((2 as i32)) as u32);
__init[5].ee_mask = (((4 as i32)) as u32);
__init[5].pollcfg = (0 as u32);
__init[5].doorbell = (((2 as i32)) as u32);
__init[5].lpm_notify = ((0 as i32)) != 0;
__init[5].offload_channel = ((0 as i32)) != 0;
__init[5].doorbell_mode_switch = ((0 as i32)) != 0;
__init } };
    pub static mut cnss_mhi_events: [mhi_event_config; 4] = unsafe { { let mut __init: [mhi_event_config; 4] = core::mem::zeroed();
__init[0].num_elements = (((32 as i32)) as u32);
__init[0].irq_moderation_ms = (0 as u32);
__init[0].irq = (((1 as i32)) as u32);
__init[0].mode = (((2 as i32)) as u32);
__init[0].data_type = (((1 as i32)) as u32);
__init[0].priority = (0 as u32);
__init[0].hardware_event = ((0 as i32)) != 0;
__init[0].client_managed = ((0 as i32)) != 0;
__init[0].offload_channel = ((0 as i32)) != 0;
__init[1].num_elements = (((256 as i32)) as u32);
__init[1].irq_moderation_ms = (0 as u32);
__init[1].irq = (((2 as i32)) as u32);
__init[1].mode = (((2 as i32)) as u32);
__init[1].priority = (((1 as i32)) as u32);
__init[1].hardware_event = ((0 as i32)) != 0;
__init[1].client_managed = ((0 as i32)) != 0;
__init[1].offload_channel = ((0 as i32)) != 0;
__init[2].num_elements = (((32 as i32)) as u32);
__init[2].irq_moderation_ms = (0 as u32);
__init[2].irq = (((1 as i32)) as u32);
__init[2].mode = (((2 as i32)) as u32);
__init[2].data_type = (((2 as i32)) as u32);
__init[2].priority = (((2 as i32)) as u32);
__init[2].hardware_event = ((0 as i32)) != 0;
__init[2].client_managed = ((0 as i32)) != 0;
__init[2].offload_channel = ((0 as i32)) != 0;
__init[3].num_elements = (((256 as i32)) as u32);
__init[3].irq_moderation_ms = (0 as u32);
__init[3].irq = (((2 as i32)) as u32);
__init[3].mode = (((2 as i32)) as u32);
__init[3].data_type = (0 as u32);
__init[3].priority = (((1 as i32)) as u32);
__init[3].hardware_event = ((0 as i32)) != 0;
__init[3].client_managed = ((1 as i32)) != 0;
__init[3].offload_channel = ((1 as i32)) != 0;
__init } };
    pub static cnss_mhi_config_no_diag: mhi_controller_config = unsafe { { let mut __init: mhi_controller_config = core::mem::zeroed();
__init.max_channels = (((72 as i32)) as u32);
__init.timeout_ms = (((10000 as i32)) as u32);
__init.use_bounce_buf = ((0 as i32)) != 0;
__init.buf_len = (((32768 as i32)) as u32);
__init.num_channels = (((8 as u64)) as u32);
__init.ch_cfg = (((&raw const (cnss_mhi_channels_no_diag))) as *const mhi_channel_config);
__init.num_events = (((4 as u64)) as u32);
__init.event_cfg = (((&raw mut (cnss_mhi_events))) as *mut mhi_event_config);
__init.m2_no_db = ((1 as i32)) != 0;
__init } };
    pub static cnss_mhi_config_default: mhi_controller_config = unsafe { { let mut __init: mhi_controller_config = core::mem::zeroed();
__init.max_channels = (((72 as i32)) as u32);
__init.timeout_ms = (((10000 as i32)) as u32);
__init.use_bounce_buf = ((0 as i32)) != 0;
__init.buf_len = (((32768 as i32)) as u32);
__init.num_channels = (((10 as u64)) as u32);
__init.ch_cfg = (((&raw const (cnss_mhi_channels))) as *const mhi_channel_config);
__init.num_events = (((4 as u64)) as u32);
__init.event_cfg = (((&raw mut (cnss_mhi_events))) as *mut mhi_event_config);
__init.m2_no_db = ((1 as i32)) != 0;
__init } };
    pub static cnss_mhi_config_genoa: mhi_controller_config = unsafe { { let mut __init: mhi_controller_config = core::mem::zeroed();
__init.max_channels = (((32 as i32)) as u32);
__init.timeout_ms = (((10000 as i32)) as u32);
__init.use_bounce_buf = ((0 as i32)) != 0;
__init.buf_len = (((32768 as i32)) as u32);
__init.num_channels = (((6 as u64)) as u32);
__init.ch_cfg = (((&raw const (cnss_mhi_channels_genoa))) as *const mhi_channel_config);
__init.num_events = (((3 as u64)) as u32);
__init.event_cfg = (((&raw mut (cnss_mhi_events))) as *mut mhi_event_config);
__init.m2_no_db = ((1 as i32)) != 0;
__init.bhie_offset = (((804 as i32)) as u32);
__init } };
    pub static cnss_mhi_config_no_satellite: mhi_controller_config = unsafe { { let mut __init: mhi_controller_config = core::mem::zeroed();
__init.max_channels = (((32 as i32)) as u32);
__init.timeout_ms = (((10000 as i32)) as u32);
__init.use_bounce_buf = ((0 as i32)) != 0;
__init.buf_len = (((32768 as i32)) as u32);
__init.num_channels = (((6 as u64)) as u32);
__init.ch_cfg = (((&raw const (cnss_mhi_channels))) as *const mhi_channel_config);
__init.num_events = (((3 as u64)) as u32);
__init.event_cfg = (((&raw mut (cnss_mhi_events))) as *mut mhi_event_config);
__init.m2_no_db = ((1 as i32)) != 0;
__init } };
    pub static mut ce_src: [cnss_pci_reg; 9] = unsafe { { let mut __init: [cnss_pci_reg; 9] = core::mem::zeroed();
__init[0].name = ((b"SRC_RING_BASE_LSB\0".as_ptr()) as *mut u8);
__init[0].offset = (0 as u32);
__init[1].name = ((b"SRC_RING_BASE_MSB\0".as_ptr()) as *mut u8);
__init[1].offset = (((4 as i32)) as u32);
__init[2].name = ((b"SRC_RING_ID\0".as_ptr()) as *mut u8);
__init[2].offset = (((8 as i32)) as u32);
__init[3].name = ((b"SRC_RING_MISC\0".as_ptr()) as *mut u8);
__init[3].offset = (((16 as i32)) as u32);
__init[4].name = ((b"SRC_CTRL\0".as_ptr()) as *mut u8);
__init[4].offset = (((88 as i32)) as u32);
__init[5].name = ((b"SRC_R0_CE_CH_SRC_IS\0".as_ptr()) as *mut u8);
__init[5].offset = (((92 as i32)) as u32);
__init[6].name = ((b"SRC_RING_HP\0".as_ptr()) as *mut u8);
__init[6].offset = (((1024 as i32)) as u32);
__init[7].name = ((b"SRC_RING_TP\0".as_ptr()) as *mut u8);
__init[7].offset = (((1028 as i32)) as u32);
__init[8].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut ce_dst: [cnss_pci_reg; 16] = unsafe { { let mut __init: [cnss_pci_reg; 16] = core::mem::zeroed();
__init[0].name = ((b"DEST_RING_BASE_LSB\0".as_ptr()) as *mut u8);
__init[0].offset = (0 as u32);
__init[1].name = ((b"DEST_RING_BASE_MSB\0".as_ptr()) as *mut u8);
__init[1].offset = (((4 as i32)) as u32);
__init[2].name = ((b"DEST_RING_ID\0".as_ptr()) as *mut u8);
__init[2].offset = (((8 as i32)) as u32);
__init[3].name = ((b"DEST_RING_MISC\0".as_ptr()) as *mut u8);
__init[3].offset = (((16 as i32)) as u32);
__init[4].name = ((b"DEST_CTRL\0".as_ptr()) as *mut u8);
__init[4].offset = (((176 as i32)) as u32);
__init[5].name = ((b"CE_CH_DST_IS\0".as_ptr()) as *mut u8);
__init[5].offset = (((180 as i32)) as u32);
__init[6].name = ((b"CE_CH_DEST_CTRL2\0".as_ptr()) as *mut u8);
__init[6].offset = (((184 as i32)) as u32);
__init[7].name = ((b"DEST_RING_HP\0".as_ptr()) as *mut u8);
__init[7].offset = (((1024 as i32)) as u32);
__init[8].name = ((b"DEST_RING_TP\0".as_ptr()) as *mut u8);
__init[8].offset = (((1028 as i32)) as u32);
__init[9].name = ((b"STATUS_RING_BASE_LSB\0".as_ptr()) as *mut u8);
__init[9].offset = (((88 as i32)) as u32);
__init[10].name = ((b"STATUS_RING_BASE_MSB\0".as_ptr()) as *mut u8);
__init[10].offset = (((92 as i32)) as u32);
__init[11].name = ((b"STATUS_RING_ID\0".as_ptr()) as *mut u8);
__init[11].offset = (((96 as i32)) as u32);
__init[12].name = ((b"STATUS_RING_MISC\0".as_ptr()) as *mut u8);
__init[12].offset = (((104 as i32)) as u32);
__init[13].name = ((b"STATUS_RING_HP\0".as_ptr()) as *mut u8);
__init[13].offset = (((1032 as i32)) as u32);
__init[14].name = ((b"STATUS_RING_TP\0".as_ptr()) as *mut u8);
__init[14].offset = (((1036 as i32)) as u32);
__init[15].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut ce_cmn: [cnss_pci_reg; 6] = unsafe { { let mut __init: [cnss_pci_reg; 6] = core::mem::zeroed();
__init[0].name = ((b"GXI_ERR_INTS\0".as_ptr()) as *mut u8);
__init[0].offset = (((20 as i32)) as u32);
__init[1].name = ((b"GXI_ERR_STATS\0".as_ptr()) as *mut u8);
__init[1].offset = (((24 as i32)) as u32);
__init[2].name = ((b"GXI_WDOG_STATUS\0".as_ptr()) as *mut u8);
__init[2].offset = (((44 as i32)) as u32);
__init[3].name = ((b"TARGET_IE_0\0".as_ptr()) as *mut u8);
__init[3].offset = (((72 as i32)) as u32);
__init[4].name = ((b"TARGET_IE_1\0".as_ptr()) as *mut u8);
__init[4].offset = (((76 as i32)) as u32);
__init[5].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut qdss_csr: [cnss_pci_reg; 5] = unsafe { { let mut __init: [cnss_pci_reg; 5] = core::mem::zeroed();
__init[0].name = ((b"QDSSCSR_ETRIRQCTRL\0".as_ptr()) as *mut u8);
__init[0].offset = (((108 as i32)) as u32);
__init[1].name = ((b"QDSSCSR_PRESERVEETF\0".as_ptr()) as *mut u8);
__init[1].offset = (((112 as i32)) as u32);
__init[2].name = ((b"QDSSCSR_PRESERVEETR0\0".as_ptr()) as *mut u8);
__init[2].offset = (((116 as i32)) as u32);
__init[3].name = ((b"QDSSCSR_PRESERVEETR1\0".as_ptr()) as *mut u8);
__init[3].offset = (((120 as i32)) as u32);
__init[4].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut pci_scratch: [cnss_pci_reg; 4] = unsafe { { let mut __init: [cnss_pci_reg; 4] = core::mem::zeroed();
__init[0].name = ((b"PCIE_SCRATCH_0\0".as_ptr()) as *mut u8);
__init[0].offset = (((31473728 as i32)) as u32);
__init[1].name = ((b"PCIE_SCRATCH_1\0".as_ptr()) as *mut u8);
__init[1].offset = (((31473732 as i32)) as u32);
__init[2].name = ((b"PCIE_SCRATCH_2\0".as_ptr()) as *mut u8);
__init[2].offset = (((31473756 as i32)) as u32);
__init[3].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut pci_bhi_debug: [cnss_pci_reg; 12] = unsafe { { let mut __init: [cnss_pci_reg; 12] = core::mem::zeroed();
__init[0].name = ((b"PCIE_BHIE_DEBUG_0\0".as_ptr()) as *mut u8);
__init[0].offset = (((31515072 as i32)) as u32);
__init[1].name = ((b"PCIE_BHIE_DEBUG_1\0".as_ptr()) as *mut u8);
__init[1].offset = (((31515076 as i32)) as u32);
__init[2].name = ((b"PCIE_BHIE_DEBUG_2\0".as_ptr()) as *mut u8);
__init[2].offset = (((31515080 as i32)) as u32);
__init[3].name = ((b"PCIE_BHIE_DEBUG_3\0".as_ptr()) as *mut u8);
__init[3].offset = (((31515084 as i32)) as u32);
__init[4].name = ((b"PCIE_BHIE_DEBUG_4\0".as_ptr()) as *mut u8);
__init[4].offset = (((31515088 as i32)) as u32);
__init[5].name = ((b"PCIE_BHIE_DEBUG_5\0".as_ptr()) as *mut u8);
__init[5].offset = (((31515092 as i32)) as u32);
__init[6].name = ((b"PCIE_BHIE_DEBUG_6\0".as_ptr()) as *mut u8);
__init[6].offset = (((31515096 as i32)) as u32);
__init[7].name = ((b"PCIE_BHIE_DEBUG_7\0".as_ptr()) as *mut u8);
__init[7].offset = (((31515100 as i32)) as u32);
__init[8].name = ((b"PCIE_BHIE_DEBUG_8\0".as_ptr()) as *mut u8);
__init[8].offset = (((31515104 as i32)) as u32);
__init[9].name = ((b"PCIE_BHIE_DEBUG_9\0".as_ptr()) as *mut u8);
__init[9].offset = (((31515108 as i32)) as u32);
__init[10].name = ((b"PCIE_BHIE_DEBUG_10\0".as_ptr()) as *mut u8);
__init[10].offset = (((31515112 as i32)) as u32);
__init[11].name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init } };
    pub static mut wcss_reg_access_seq: [cnss_misc_reg; 64] = unsafe { { let mut __init: [cnss_misc_reg; 64] = core::mem::zeroed();
__init[0].dev_mask = (((1 as i32)) as u64);
__init[0].wr = (0 as u8);
__init[0].offset = (((31720028 as i32)) as u32);
__init[0].val = (0 as u32);
__init[1].dev_mask = (((1 as i32)) as u64);
__init[1].wr = (((1 as i32)) as u8);
__init[1].offset = (((31720028 as i32)) as u32);
__init[1].val = (((2050 as i32)) as u32);
__init[2].dev_mask = (((1 as i32)) as u64);
__init[2].wr = (0 as u8);
__init[2].offset = (((31720028 as i32)) as u32);
__init[2].val = (0 as u32);
__init[3].dev_mask = (((1 as i32)) as u64);
__init[3].wr = (0 as u8);
__init[3].offset = (((13632000 as i32)) as u32);
__init[3].val = (0 as u32);
__init[4].dev_mask = (((1 as i32)) as u64);
__init[4].wr = (((1 as i32)) as u8);
__init[4].offset = (((31720028 as i32)) as u32);
__init[4].val = (((2053 as i32)) as u32);
__init[5].dev_mask = (((1 as i32)) as u64);
__init[5].wr = (0 as u8);
__init[5].offset = (((31720028 as i32)) as u32);
__init[5].val = (0 as u32);
__init[6].dev_mask = (((1 as i32)) as u64);
__init[6].wr = (0 as u8);
__init[6].offset = (((11927908 as i32)) as u32);
__init[6].val = (0 as u32);
__init[7].dev_mask = (((1 as i32)) as u64);
__init[7].wr = (0 as u8);
__init[7].offset = (((11993216 as i32)) as u32);
__init[7].val = (0 as u32);
__init[8].dev_mask = (((1 as i32)) as u64);
__init[8].wr = (0 as u8);
__init[8].offset = (((11993312 as i32)) as u32);
__init[8].val = (0 as u32);
__init[9].dev_mask = (((1 as i32)) as u64);
__init[9].wr = (0 as u8);
__init[9].offset = (((11993296 as i32)) as u32);
__init[9].val = (0 as u32);
__init[10].dev_mask = (((1 as i32)) as u64);
__init[10].wr = (0 as u8);
__init[10].offset = (((11993120 as i32)) as u32);
__init[10].val = (0 as u32);
__init[11].dev_mask = (((1 as i32)) as u64);
__init[11].wr = (((1 as i32)) as u8);
__init[11].offset = (((11993116 as i32)) as u32);
__init[11].val = (((13 as i32)) as u32);
__init[12].dev_mask = (((1 as i32)) as u64);
__init[12].wr = (0 as u8);
__init[12].offset = (((11993128 as i32)) as u32);
__init[12].val = (0 as u32);
__init[13].dev_mask = (((1 as i32)) as u64);
__init[13].wr = (0 as u8);
__init[13].offset = (((14352392 as i32)) as u32);
__init[13].val = (0 as u32);
__init[14].dev_mask = (((1 as i32)) as u64);
__init[14].wr = (((1 as i32)) as u8);
__init[14].offset = (((14352392 as i32)) as u32);
__init[14].val = (0 as u32);
__init[15].dev_mask = (((1 as i32)) as u64);
__init[15].wr = (((1 as i32)) as u8);
__init[15].offset = (((13639680 as i32)) as u32);
__init[15].val = (((8 as i32)) as u32);
__init[16].dev_mask = (((1 as i32)) as u64);
__init[16].wr = (0 as u8);
__init[16].offset = (((13639684 as i32)) as u32);
__init[16].val = (0 as u32);
__init[17].dev_mask = (((1 as i32)) as u64);
__init[17].wr = (0 as u8);
__init[17].offset = (((14352396 as i32)) as u32);
__init[17].val = (0 as u32);
__init[18].dev_mask = (((1 as i32)) as u64);
__init[18].wr = (0 as u8);
__init[18].offset = (((14352432 as i32)) as u32);
__init[18].val = (0 as u32);
__init[19].dev_mask = (((1 as i32)) as u64);
__init[19].wr = (0 as u8);
__init[19].offset = (((14353408 as i32)) as u32);
__init[19].val = (0 as u32);
__init[20].dev_mask = (((1 as i32)) as u64);
__init[20].wr = (0 as u8);
__init[20].offset = (((14353444 as i32)) as u32);
__init[20].val = (0 as u32);
__init[21].dev_mask = (((1 as i32)) as u64);
__init[21].wr = (0 as u8);
__init[21].offset = (((14222208 as i32)) as u32);
__init[21].val = (0 as u32);
__init[22].dev_mask = (((1 as i32)) as u64);
__init[22].wr = (0 as u8);
__init[22].offset = (((14222212 as i32)) as u32);
__init[22].val = (0 as u32);
__init[23].dev_mask = (((1 as i32)) as u64);
__init[23].wr = (0 as u8);
__init[23].offset = (((14222216 as i32)) as u32);
__init[23].val = (0 as u32);
__init[24].dev_mask = (((1 as i32)) as u64);
__init[24].wr = (0 as u8);
__init[24].offset = (((14222220 as i32)) as u32);
__init[24].val = (0 as u32);
__init[25].dev_mask = (((1 as i32)) as u64);
__init[25].wr = (0 as u8);
__init[25].offset = (((14222224 as i32)) as u32);
__init[25].val = (0 as u32);
__init[26].dev_mask = (((1 as i32)) as u64);
__init[26].wr = (0 as u8);
__init[26].offset = (((14222228 as i32)) as u32);
__init[26].val = (0 as u32);
__init[27].dev_mask = (((1 as i32)) as u64);
__init[27].wr = (0 as u8);
__init[27].offset = (((14222232 as i32)) as u32);
__init[27].val = (0 as u32);
__init[28].dev_mask = (((1 as i32)) as u64);
__init[28].wr = (0 as u8);
__init[28].offset = (((14221568 as i32)) as u32);
__init[28].val = (0 as u32);
__init[29].dev_mask = (((1 as i32)) as u64);
__init[29].wr = (0 as u8);
__init[29].offset = (((14221572 as i32)) as u32);
__init[29].val = (0 as u32);
__init[30].dev_mask = (((1 as i32)) as u64);
__init[30].wr = (0 as u8);
__init[30].offset = (((14221576 as i32)) as u32);
__init[30].val = (0 as u32);
__init[31].dev_mask = (((1 as i32)) as u64);
__init[31].wr = (0 as u8);
__init[31].offset = (((14221580 as i32)) as u32);
__init[31].val = (0 as u32);
__init[32].dev_mask = (((1 as i32)) as u64);
__init[32].wr = (0 as u8);
__init[32].offset = (((14221584 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].dev_mask = (((1 as i32)) as u64);
__init[33].wr = (0 as u8);
__init[33].offset = (((14221588 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].dev_mask = (((1 as i32)) as u64);
__init[34].wr = (0 as u8);
__init[34].offset = (((14221592 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].dev_mask = (((1 as i32)) as u64);
__init[35].wr = (0 as u8);
__init[35].offset = (((14222592 as i32)) as u32);
__init[35].val = (0 as u32);
__init[36].dev_mask = (((1 as i32)) as u64);
__init[36].wr = (0 as u8);
__init[36].offset = (((14222596 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].dev_mask = (((1 as i32)) as u64);
__init[37].wr = (0 as u8);
__init[37].offset = (((14222600 as i32)) as u32);
__init[37].val = (0 as u32);
__init[38].dev_mask = (((1 as i32)) as u64);
__init[38].wr = (0 as u8);
__init[38].offset = (((14222604 as i32)) as u32);
__init[38].val = (0 as u32);
__init[39].dev_mask = (((1 as i32)) as u64);
__init[39].wr = (0 as u8);
__init[39].offset = (((14222608 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].dev_mask = (((1 as i32)) as u64);
__init[40].wr = (0 as u8);
__init[40].offset = (((14222612 as i32)) as u32);
__init[40].val = (0 as u32);
__init[41].dev_mask = (((1 as i32)) as u64);
__init[41].wr = (0 as u8);
__init[41].offset = (((14222616 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].dev_mask = (((1 as i32)) as u64);
__init[42].wr = (((1 as i32)) as u8);
__init[42].offset = (((13639680 as i32)) as u32);
__init[42].val = (((196672 as i32)) as u32);
__init[43].dev_mask = (((1 as i32)) as u64);
__init[43].wr = (0 as u8);
__init[43].offset = (((13639680 as i32)) as u32);
__init[43].val = (0 as u32);
__init[44].dev_mask = (((1 as i32)) as u64);
__init[44].wr = (0 as u8);
__init[44].offset = (((13639684 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].dev_mask = (((1 as i32)) as u64);
__init[45].wr = (0 as u8);
__init[45].offset = (((13639684 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].dev_mask = (((1 as i32)) as u64);
__init[46].wr = (0 as u8);
__init[46].offset = (((13639684 as i32)) as u32);
__init[46].val = (0 as u32);
__init[47].dev_mask = (((1 as i32)) as u64);
__init[47].wr = (((1 as i32)) as u8);
__init[47].offset = (((13639680 as i32)) as u32);
__init[47].val = (((196869 as i32)) as u32);
__init[48].dev_mask = (((1 as i32)) as u64);
__init[48].wr = (0 as u8);
__init[48].offset = (((13639680 as i32)) as u32);
__init[48].val = (0 as u32);
__init[49].dev_mask = (((1 as i32)) as u64);
__init[49].wr = (0 as u8);
__init[49].offset = (((13639684 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].dev_mask = (((1 as i32)) as u64);
__init[50].wr = (0 as u8);
__init[50].offset = (((13639684 as i32)) as u32);
__init[50].val = (0 as u32);
__init[51].dev_mask = (((1 as i32)) as u64);
__init[51].wr = (0 as u8);
__init[51].offset = (((13639684 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].dev_mask = (((1 as i32)) as u64);
__init[52].wr = (0 as u8);
__init[52].offset = (((13639684 as i32)) as u32);
__init[52].val = (0 as u32);
__init[53].dev_mask = (((1 as i32)) as u64);
__init[53].wr = (0 as u8);
__init[53].offset = (((13639684 as i32)) as u32);
__init[53].val = (0 as u32);
__init[54].dev_mask = (((1 as i32)) as u64);
__init[54].wr = (0 as u8);
__init[54].offset = (((13639684 as i32)) as u32);
__init[54].val = (0 as u32);
__init[55].dev_mask = (((1 as i32)) as u64);
__init[55].wr = (0 as u8);
__init[55].offset = (((13639684 as i32)) as u32);
__init[55].val = (0 as u32);
__init[56].dev_mask = (((1 as i32)) as u64);
__init[56].wr = (0 as u8);
__init[56].offset = (((13639680 as i32)) as u32);
__init[56].val = (0 as u32);
__init[57].dev_mask = (((1 as i32)) as u64);
__init[57].wr = (0 as u8);
__init[57].offset = (((12780188 as i32)) as u32);
__init[57].val = (0 as u32);
__init[58].dev_mask = (((1 as i32)) as u64);
__init[58].wr = (0 as u8);
__init[58].offset = (((12780220 as i32)) as u32);
__init[58].val = (0 as u32);
__init[59].dev_mask = (((1 as i32)) as u64);
__init[59].wr = (0 as u8);
__init[59].offset = (((12780184 as i32)) as u32);
__init[59].val = (0 as u32);
__init[60].dev_mask = (((1 as i32)) as u64);
__init[60].wr = (0 as u8);
__init[60].offset = (((12779716 as i32)) as u32);
__init[60].val = (0 as u32);
__init[61].dev_mask = (((1 as i32)) as u64);
__init[61].wr = (0 as u8);
__init[61].offset = (((12779832 as i32)) as u32);
__init[61].val = (0 as u32);
__init[62].dev_mask = (((1 as i32)) as u64);
__init[62].wr = (0 as u8);
__init[62].offset = (((11993448 as i32)) as u32);
__init[62].val = (0 as u32);
__init[63].dev_mask = (((1 as i32)) as u64);
__init[63].wr = (0 as u8);
__init[63].offset = (((11993304 as i32)) as u32);
__init[63].val = (0 as u32);
__init } };
    pub static mut pcie_reg_access_seq: [cnss_misc_reg; 45] = unsafe { { let mut __init: [cnss_misc_reg; 45] = core::mem::zeroed();
__init[0].dev_mask = (((1 as i32)) as u64);
__init[0].wr = (0 as u8);
__init[0].offset = (((31469888 as i32)) as u32);
__init[0].val = (0 as u32);
__init[1].dev_mask = (((1 as i32)) as u64);
__init[1].wr = (0 as u8);
__init[1].offset = (((31473748 as i32)) as u32);
__init[1].val = (0 as u32);
__init[2].dev_mask = (((1 as i32)) as u64);
__init[2].wr = (((1 as i32)) as u8);
__init[2].offset = (((31473748 as i32)) as u32);
__init[2].val = (((24 as i32)) as u32);
__init[3].dev_mask = (((1 as i32)) as u64);
__init[3].wr = (0 as u8);
__init[3].offset = (((31473748 as i32)) as u32);
__init[3].val = (0 as u32);
__init[4].dev_mask = (((1 as i32)) as u64);
__init[4].wr = (0 as u8);
__init[4].offset = (((31473748 as i32)) as u32);
__init[4].val = (0 as u32);
__init[5].dev_mask = (((1 as i32)) as u64);
__init[5].wr = (0 as u8);
__init[5].offset = (((31473752 as i32)) as u32);
__init[5].val = (0 as u32);
__init[6].dev_mask = (((1 as i32)) as u64);
__init[6].wr = (0 as u8);
__init[6].offset = (((31477904 as i32)) as u32);
__init[6].val = (0 as u32);
__init[7].dev_mask = (((1 as i32)) as u64);
__init[7].wr = (0 as u8);
__init[7].offset = (((25399300 as i32)) as u32);
__init[7].val = (0 as u32);
__init[8].dev_mask = (((1 as i32)) as u64);
__init[8].wr = (0 as u8);
__init[8].offset = (((25399304 as i32)) as u32);
__init[8].val = (0 as u32);
__init[9].dev_mask = (((1 as i32)) as u64);
__init[9].wr = (0 as u8);
__init[9].offset = (((25399308 as i32)) as u32);
__init[9].val = (0 as u32);
__init[10].dev_mask = (((1 as i32)) as u64);
__init[10].wr = (0 as u8);
__init[10].offset = (((25407492 as i32)) as u32);
__init[10].val = (0 as u32);
__init[11].dev_mask = (((1 as i32)) as u64);
__init[11].wr = (0 as u8);
__init[11].offset = (((25407496 as i32)) as u32);
__init[11].val = (0 as u32);
__init[12].dev_mask = (((1 as i32)) as u64);
__init[12].wr = (0 as u8);
__init[12].offset = (((25407500 as i32)) as u32);
__init[12].val = (0 as u32);
__init[13].dev_mask = (((1 as i32)) as u64);
__init[13].wr = (0 as u8);
__init[13].offset = (((31490480 as i32)) as u32);
__init[13].val = (0 as u32);
__init[14].dev_mask = (((1 as i32)) as u64);
__init[14].wr = (0 as u8);
__init[14].offset = (((31490084 as i32)) as u32);
__init[14].val = (0 as u32);
__init[15].dev_mask = (((1 as i32)) as u64);
__init[15].wr = (0 as u8);
__init[15].offset = (((31490088 as i32)) as u32);
__init[15].val = (0 as u32);
__init[16].dev_mask = (((1 as i32)) as u64);
__init[16].wr = (0 as u8);
__init[16].offset = (((31490592 as i32)) as u32);
__init[16].val = (0 as u32);
__init[17].dev_mask = (((1 as i32)) as u64);
__init[17].wr = (0 as u8);
__init[17].offset = (((31490596 as i32)) as u32);
__init[17].val = (0 as u32);
__init[18].dev_mask = (((1 as i32)) as u64);
__init[18].wr = (0 as u8);
__init[18].offset = (((31490604 as i32)) as u32);
__init[18].val = (0 as u32);
__init[19].dev_mask = (((1 as i32)) as u64);
__init[19].wr = (0 as u8);
__init[19].offset = (((31501312 as i32)) as u32);
__init[19].val = (0 as u32);
__init[20].dev_mask = (((1 as i32)) as u64);
__init[20].wr = (0 as u8);
__init[20].offset = (((31491376 as i32)) as u32);
__init[20].val = (0 as u32);
__init[21].dev_mask = (((1 as i32)) as u64);
__init[21].wr = (0 as u8);
__init[21].offset = (((31491372 as i32)) as u32);
__init[21].val = (0 as u32);
__init[22].dev_mask = (((1 as i32)) as u64);
__init[22].wr = (0 as u8);
__init[22].offset = (((31490420 as i32)) as u32);
__init[22].val = (0 as u32);
__init[23].dev_mask = (((1 as i32)) as u64);
__init[23].wr = (0 as u8);
__init[23].offset = (((31490424 as i32)) as u32);
__init[23].val = (0 as u32);
__init[24].dev_mask = (((1 as i32)) as u64);
__init[24].wr = (0 as u8);
__init[24].offset = (((31491280 as i32)) as u32);
__init[24].val = (0 as u32);
__init[25].dev_mask = (((1 as i32)) as u64);
__init[25].wr = (0 as u8);
__init[25].offset = (((31491284 as i32)) as u32);
__init[25].val = (0 as u32);
__init[26].dev_mask = (((1 as i32)) as u64);
__init[26].wr = (0 as u8);
__init[26].offset = (((31517832 as i32)) as u32);
__init[26].val = (0 as u32);
__init[27].dev_mask = (((1 as i32)) as u64);
__init[27].wr = (0 as u8);
__init[27].offset = (((31517704 as i32)) as u32);
__init[27].val = (0 as u32);
__init[28].dev_mask = (((1 as i32)) as u64);
__init[28].wr = (0 as u8);
__init[28].offset = (((31491648 as i32)) as u32);
__init[28].val = (0 as u32);
__init[29].dev_mask = (((1 as i32)) as u64);
__init[29].wr = (0 as u8);
__init[29].offset = (((31491376 as i32)) as u32);
__init[29].val = (0 as u32);
__init[30].dev_mask = (((1 as i32)) as u64);
__init[30].wr = (0 as u8);
__init[30].offset = (((31517700 as i32)) as u32);
__init[30].val = (0 as u32);
__init[31].dev_mask = (((1 as i32)) as u64);
__init[31].wr = (0 as u8);
__init[31].offset = (((31517708 as i32)) as u32);
__init[31].val = (0 as u32);
__init[32].dev_mask = (((1 as i32)) as u64);
__init[32].wr = (0 as u8);
__init[32].offset = (((31517828 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].dev_mask = (((1 as i32)) as u64);
__init[33].wr = (0 as u8);
__init[33].offset = (((31517832 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].dev_mask = (((1 as i32)) as u64);
__init[34].wr = (0 as u8);
__init[34].offset = (((31469768 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].dev_mask = (((1 as i32)) as u64);
__init[35].wr = (0 as u8);
__init[35].offset = (((31469772 as i32)) as u32);
__init[35].val = (0 as u32);
__init[36].dev_mask = (((1 as i32)) as u64);
__init[36].wr = (0 as u8);
__init[36].offset = (((31469884 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].dev_mask = (((1 as i32)) as u64);
__init[37].wr = (0 as u8);
__init[37].offset = (((31469888 as i32)) as u32);
__init[37].val = (0 as u32);
__init[38].dev_mask = (((1 as i32)) as u64);
__init[38].wr = (0 as u8);
__init[38].offset = (((11927932 as i32)) as u32);
__init[38].val = (0 as u32);
__init[39].dev_mask = (((1 as i32)) as u64);
__init[39].wr = (0 as u8);
__init[39].offset = (((11927952 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].dev_mask = (((1 as i32)) as u64);
__init[40].wr = (0 as u8);
__init[40].offset = (((11927948 as i32)) as u32);
__init[40].val = (0 as u32);
__init[41].dev_mask = (((1 as i32)) as u64);
__init[41].wr = (0 as u8);
__init[41].offset = (((11927928 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].dev_mask = (((1 as i32)) as u64);
__init[42].wr = (0 as u8);
__init[42].offset = (((11927728 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].dev_mask = (((1 as i32)) as u64);
__init[43].wr = (0 as u8);
__init[43].offset = (((11927620 as i32)) as u32);
__init[43].val = (0 as u32);
__init[44].dev_mask = (((1 as i32)) as u64);
__init[44].wr = (0 as u8);
__init[44].offset = (((31515176 as i32)) as u32);
__init[44].val = (0 as u32);
__init } };
    pub static mut wlaon_reg_access_seq: [cnss_misc_reg; 131] = unsafe { { let mut __init: [cnss_misc_reg; 131] = core::mem::zeroed();
__init[0].dev_mask = (((3 as i32)) as u64);
__init[0].wr = (0 as u8);
__init[0].offset = (((33030144 as i32)) as u32);
__init[0].val = (0 as u32);
__init[1].dev_mask = (((3 as i32)) as u64);
__init[1].wr = (0 as u8);
__init[1].offset = (((33030148 as i32)) as u32);
__init[1].val = (0 as u32);
__init[2].dev_mask = (((3 as i32)) as u64);
__init[2].wr = (0 as u8);
__init[2].offset = (((33030152 as i32)) as u32);
__init[2].val = (0 as u32);
__init[3].dev_mask = (((3 as i32)) as u64);
__init[3].wr = (0 as u8);
__init[3].offset = (((33030156 as i32)) as u32);
__init[3].val = (0 as u32);
__init[4].dev_mask = (((3 as i32)) as u64);
__init[4].wr = (0 as u8);
__init[4].offset = (((33030172 as i32)) as u32);
__init[4].val = (0 as u32);
__init[5].dev_mask = (((3 as i32)) as u64);
__init[5].wr = (0 as u8);
__init[5].offset = (((33030180 as i32)) as u32);
__init[5].val = (0 as u32);
__init[6].dev_mask = (((3 as i32)) as u64);
__init[6].wr = (0 as u8);
__init[6].offset = (((33030184 as i32)) as u32);
__init[6].val = (0 as u32);
__init[7].dev_mask = (((3 as i32)) as u64);
__init[7].wr = (0 as u8);
__init[7].offset = (((33030188 as i32)) as u32);
__init[7].val = (0 as u32);
__init[8].dev_mask = (((3 as i32)) as u64);
__init[8].wr = (0 as u8);
__init[8].offset = (((33030192 as i32)) as u32);
__init[8].val = (0 as u32);
__init[9].dev_mask = (((2 as i32)) as u64);
__init[9].wr = (0 as u8);
__init[9].offset = (((33030196 as i32)) as u32);
__init[9].val = (0 as u32);
__init[10].dev_mask = (((2 as i32)) as u64);
__init[10].wr = (0 as u8);
__init[10].offset = (((33030200 as i32)) as u32);
__init[10].val = (0 as u32);
__init[11].dev_mask = (((2 as i32)) as u64);
__init[11].wr = (0 as u8);
__init[11].offset = (((33030208 as i32)) as u32);
__init[11].val = (0 as u32);
__init[12].dev_mask = (((2 as i32)) as u64);
__init[12].wr = (0 as u8);
__init[12].offset = (((33030212 as i32)) as u32);
__init[12].val = (0 as u32);
__init[13].dev_mask = (((2 as i32)) as u64);
__init[13].wr = (0 as u8);
__init[13].offset = (((33030216 as i32)) as u32);
__init[13].val = (0 as u32);
__init[14].dev_mask = (((2 as i32)) as u64);
__init[14].wr = (0 as u8);
__init[14].offset = (((33030220 as i32)) as u32);
__init[14].val = (0 as u32);
__init[15].dev_mask = (((2 as i32)) as u64);
__init[15].wr = (0 as u8);
__init[15].offset = (((33030224 as i32)) as u32);
__init[15].val = (0 as u32);
__init[16].dev_mask = (((2 as i32)) as u64);
__init[16].wr = (0 as u8);
__init[16].offset = (((33030228 as i32)) as u32);
__init[16].val = (0 as u32);
__init[17].dev_mask = (((2 as i32)) as u64);
__init[17].wr = (0 as u8);
__init[17].offset = (((33030232 as i32)) as u32);
__init[17].val = (0 as u32);
__init[18].dev_mask = (((2 as i32)) as u64);
__init[18].wr = (0 as u8);
__init[18].offset = (((33030236 as i32)) as u32);
__init[18].val = (0 as u32);
__init[19].dev_mask = (((2 as i32)) as u64);
__init[19].wr = (0 as u8);
__init[19].offset = (((33030240 as i32)) as u32);
__init[19].val = (0 as u32);
__init[20].dev_mask = (((2 as i32)) as u64);
__init[20].wr = (0 as u8);
__init[20].offset = (((33030244 as i32)) as u32);
__init[20].val = (0 as u32);
__init[21].dev_mask = (((2 as i32)) as u64);
__init[21].wr = (0 as u8);
__init[21].offset = (((33030248 as i32)) as u32);
__init[21].val = (0 as u32);
__init[22].dev_mask = (((2 as i32)) as u64);
__init[22].wr = (0 as u8);
__init[22].offset = (((33030252 as i32)) as u32);
__init[22].val = (0 as u32);
__init[23].dev_mask = (((2 as i32)) as u64);
__init[23].wr = (0 as u8);
__init[23].offset = (((33030256 as i32)) as u32);
__init[23].val = (0 as u32);
__init[24].dev_mask = (((2 as i32)) as u64);
__init[24].wr = (0 as u8);
__init[24].offset = (((33030260 as i32)) as u32);
__init[24].val = (0 as u32);
__init[25].dev_mask = (((2 as i32)) as u64);
__init[25].wr = (0 as u8);
__init[25].offset = (((33030264 as i32)) as u32);
__init[25].val = (0 as u32);
__init[26].dev_mask = (((2 as i32)) as u64);
__init[26].wr = (0 as u8);
__init[26].offset = (((33030268 as i32)) as u32);
__init[26].val = (0 as u32);
__init[27].dev_mask = (((2 as i32)) as u64);
__init[27].wr = (0 as u8);
__init[27].offset = (((33030272 as i32)) as u32);
__init[27].val = (0 as u32);
__init[28].dev_mask = (((2 as i32)) as u64);
__init[28].wr = (0 as u8);
__init[28].offset = (((33030320 as i32)) as u32);
__init[28].val = (0 as u32);
__init[29].dev_mask = (((2 as i32)) as u64);
__init[29].wr = (0 as u8);
__init[29].offset = (((33030324 as i32)) as u32);
__init[29].val = (0 as u32);
__init[30].dev_mask = (((2 as i32)) as u64);
__init[30].wr = (0 as u8);
__init[30].offset = (((33030336 as i32)) as u32);
__init[30].val = (0 as u32);
__init[31].dev_mask = (((2 as i32)) as u64);
__init[31].wr = (0 as u8);
__init[31].offset = (((33030340 as i32)) as u32);
__init[31].val = (0 as u32);
__init[32].dev_mask = (((2 as i32)) as u64);
__init[32].wr = (0 as u8);
__init[32].offset = (((33030344 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].dev_mask = (((2 as i32)) as u64);
__init[33].wr = (0 as u8);
__init[33].offset = (((33030348 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].dev_mask = (((2 as i32)) as u64);
__init[34].wr = (0 as u8);
__init[34].offset = (((33030352 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].dev_mask = (((2 as i32)) as u64);
__init[35].wr = (0 as u8);
__init[35].offset = (((33030356 as i32)) as u32);
__init[35].val = (0 as u32);
__init[36].dev_mask = (((2 as i32)) as u64);
__init[36].wr = (0 as u8);
__init[36].offset = (((33030360 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].dev_mask = (((3 as i32)) as u64);
__init[37].wr = (0 as u8);
__init[37].offset = (((33030400 as i32)) as u32);
__init[37].val = (0 as u32);
__init[38].dev_mask = (((3 as i32)) as u64);
__init[38].wr = (0 as u8);
__init[38].offset = (((33030408 as i32)) as u32);
__init[38].val = (0 as u32);
__init[39].dev_mask = (((3 as i32)) as u64);
__init[39].wr = (0 as u8);
__init[39].offset = (((33030412 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].dev_mask = (((3 as i32)) as u64);
__init[40].wr = (0 as u8);
__init[40].offset = (((33030424 as i32)) as u32);
__init[40].val = (0 as u32);
__init[41].dev_mask = (((3 as i32)) as u64);
__init[41].wr = (0 as u8);
__init[41].offset = (((33030428 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].dev_mask = (((3 as i32)) as u64);
__init[42].wr = (0 as u8);
__init[42].offset = (((33030432 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].dev_mask = (((3 as i32)) as u64);
__init[43].wr = (0 as u8);
__init[43].offset = (((33030640 as i32)) as u32);
__init[43].val = (0 as u32);
__init[44].dev_mask = (((3 as i32)) as u64);
__init[44].wr = (0 as u8);
__init[44].offset = (((33030644 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].dev_mask = (((3 as i32)) as u64);
__init[45].wr = (0 as u8);
__init[45].offset = (((33030648 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].dev_mask = (((3 as i32)) as u64);
__init[46].wr = (0 as u8);
__init[46].offset = (((33030656 as i32)) as u32);
__init[46].val = (0 as u32);
__init[47].dev_mask = (((3 as i32)) as u64);
__init[47].wr = (0 as u8);
__init[47].offset = (((33030660 as i32)) as u32);
__init[47].val = (0 as u32);
__init[48].dev_mask = (((3 as i32)) as u64);
__init[48].wr = (0 as u8);
__init[48].offset = (((33030664 as i32)) as u32);
__init[48].val = (0 as u32);
__init[49].dev_mask = (((3 as i32)) as u64);
__init[49].wr = (0 as u8);
__init[49].offset = (((33030668 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].dev_mask = (((3 as i32)) as u64);
__init[50].wr = (0 as u8);
__init[50].offset = (((33030672 as i32)) as u32);
__init[50].val = (0 as u32);
__init[51].dev_mask = (((3 as i32)) as u64);
__init[51].wr = (0 as u8);
__init[51].offset = (((33030676 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].dev_mask = (((3 as i32)) as u64);
__init[52].wr = (0 as u8);
__init[52].offset = (((33030680 as i32)) as u32);
__init[52].val = (0 as u32);
__init[53].dev_mask = (((3 as i32)) as u64);
__init[53].wr = (0 as u8);
__init[53].offset = (((33030684 as i32)) as u32);
__init[53].val = (0 as u32);
__init[54].dev_mask = (((3 as i32)) as u64);
__init[54].wr = (0 as u8);
__init[54].offset = (((33030688 as i32)) as u32);
__init[54].val = (0 as u32);
__init[55].dev_mask = (((3 as i32)) as u64);
__init[55].wr = (0 as u8);
__init[55].offset = (((33030912 as i32)) as u32);
__init[55].val = (0 as u32);
__init[56].dev_mask = (((3 as i32)) as u64);
__init[56].wr = (0 as u8);
__init[56].offset = (((33030916 as i32)) as u32);
__init[56].val = (0 as u32);
__init[57].dev_mask = (((3 as i32)) as u64);
__init[57].wr = (0 as u8);
__init[57].offset = (((33030920 as i32)) as u32);
__init[57].val = (0 as u32);
__init[58].dev_mask = (((3 as i32)) as u64);
__init[58].wr = (0 as u8);
__init[58].offset = (((33030924 as i32)) as u32);
__init[58].val = (0 as u32);
__init[59].dev_mask = (((3 as i32)) as u64);
__init[59].wr = (0 as u8);
__init[59].offset = (((33030928 as i32)) as u32);
__init[59].val = (0 as u32);
__init[60].dev_mask = (((3 as i32)) as u64);
__init[60].wr = (0 as u8);
__init[60].offset = (((33030932 as i32)) as u32);
__init[60].val = (0 as u32);
__init[61].dev_mask = (((3 as i32)) as u64);
__init[61].wr = (0 as u8);
__init[61].offset = (((33030936 as i32)) as u32);
__init[61].val = (0 as u32);
__init[62].dev_mask = (((3 as i32)) as u64);
__init[62].wr = (0 as u8);
__init[62].offset = (((33030940 as i32)) as u32);
__init[62].val = (0 as u32);
__init[63].dev_mask = (((3 as i32)) as u64);
__init[63].wr = (0 as u8);
__init[63].offset = (((33031168 as i32)) as u32);
__init[63].val = (0 as u32);
__init[64].dev_mask = (((3 as i32)) as u64);
__init[64].wr = (0 as u8);
__init[64].offset = (((33031172 as i32)) as u32);
__init[64].val = (0 as u32);
__init[65].dev_mask = (((3 as i32)) as u64);
__init[65].wr = (0 as u8);
__init[65].offset = (((33031176 as i32)) as u32);
__init[65].val = (0 as u32);
__init[66].dev_mask = (((3 as i32)) as u64);
__init[66].wr = (0 as u8);
__init[66].offset = (((33031180 as i32)) as u32);
__init[66].val = (0 as u32);
__init[67].dev_mask = (((3 as i32)) as u64);
__init[67].wr = (0 as u8);
__init[67].offset = (((33031184 as i32)) as u32);
__init[67].val = (0 as u32);
__init[68].dev_mask = (((3 as i32)) as u64);
__init[68].wr = (0 as u8);
__init[68].offset = (((33031188 as i32)) as u32);
__init[68].val = (0 as u32);
__init[69].dev_mask = (((3 as i32)) as u64);
__init[69].wr = (0 as u8);
__init[69].offset = (((33031424 as i32)) as u32);
__init[69].val = (0 as u32);
__init[70].dev_mask = (((3 as i32)) as u64);
__init[70].wr = (0 as u8);
__init[70].offset = (((33031428 as i32)) as u32);
__init[70].val = (0 as u32);
__init[71].dev_mask = (((3 as i32)) as u64);
__init[71].wr = (0 as u8);
__init[71].offset = (((33031432 as i32)) as u32);
__init[71].val = (0 as u32);
__init[72].dev_mask = (((3 as i32)) as u64);
__init[72].wr = (0 as u8);
__init[72].offset = (((33031436 as i32)) as u32);
__init[72].val = (0 as u32);
__init[73].dev_mask = (((3 as i32)) as u64);
__init[73].wr = (0 as u8);
__init[73].offset = (((33031440 as i32)) as u32);
__init[73].val = (0 as u32);
__init[74].dev_mask = (((3 as i32)) as u64);
__init[74].wr = (0 as u8);
__init[74].offset = (((33031444 as i32)) as u32);
__init[74].val = (0 as u32);
__init[75].dev_mask = (((3 as i32)) as u64);
__init[75].wr = (0 as u8);
__init[75].offset = (((33031680 as i32)) as u32);
__init[75].val = (0 as u32);
__init[76].dev_mask = (((3 as i32)) as u64);
__init[76].wr = (0 as u8);
__init[76].offset = (((33031684 as i32)) as u32);
__init[76].val = (0 as u32);
__init[77].dev_mask = (((3 as i32)) as u64);
__init[77].wr = (0 as u8);
__init[77].offset = (((33031688 as i32)) as u32);
__init[77].val = (0 as u32);
__init[78].dev_mask = (((3 as i32)) as u64);
__init[78].wr = (0 as u8);
__init[78].offset = (((33031692 as i32)) as u32);
__init[78].val = (0 as u32);
__init[79].dev_mask = (((3 as i32)) as u64);
__init[79].wr = (0 as u8);
__init[79].offset = (((33031696 as i32)) as u32);
__init[79].val = (0 as u32);
__init[80].dev_mask = (((3 as i32)) as u64);
__init[80].wr = (0 as u8);
__init[80].offset = (((33031700 as i32)) as u32);
__init[80].val = (0 as u32);
__init[81].dev_mask = (((3 as i32)) as u64);
__init[81].wr = (0 as u8);
__init[81].offset = (((33031704 as i32)) as u32);
__init[81].val = (0 as u32);
__init[82].dev_mask = (((3 as i32)) as u64);
__init[82].wr = (0 as u8);
__init[82].offset = (((33031708 as i32)) as u32);
__init[82].val = (0 as u32);
__init[83].dev_mask = (((3 as i32)) as u64);
__init[83].wr = (0 as u8);
__init[83].offset = (((33031712 as i32)) as u32);
__init[83].val = (0 as u32);
__init[84].dev_mask = (((3 as i32)) as u64);
__init[84].wr = (0 as u8);
__init[84].offset = (((33031716 as i32)) as u32);
__init[84].val = (0 as u32);
__init[85].dev_mask = (((3 as i32)) as u64);
__init[85].wr = (0 as u8);
__init[85].offset = (((33031720 as i32)) as u32);
__init[85].val = (0 as u32);
__init[86].dev_mask = (((3 as i32)) as u64);
__init[86].wr = (0 as u8);
__init[86].offset = (((33031724 as i32)) as u32);
__init[86].val = (0 as u32);
__init[87].dev_mask = (((3 as i32)) as u64);
__init[87].wr = (0 as u8);
__init[87].offset = (((33031728 as i32)) as u32);
__init[87].val = (0 as u32);
__init[88].dev_mask = (((3 as i32)) as u64);
__init[88].wr = (0 as u8);
__init[88].offset = (((33031732 as i32)) as u32);
__init[88].val = (0 as u32);
__init[89].dev_mask = (((3 as i32)) as u64);
__init[89].wr = (0 as u8);
__init[89].offset = (((33031736 as i32)) as u32);
__init[89].val = (0 as u32);
__init[90].dev_mask = (((3 as i32)) as u64);
__init[90].wr = (0 as u8);
__init[90].offset = (((33031740 as i32)) as u32);
__init[90].val = (0 as u32);
__init[91].dev_mask = (((3 as i32)) as u64);
__init[91].wr = (0 as u8);
__init[91].offset = (((33031744 as i32)) as u32);
__init[91].val = (0 as u32);
__init[92].dev_mask = (((3 as i32)) as u64);
__init[92].wr = (0 as u8);
__init[92].offset = (((33031748 as i32)) as u32);
__init[92].val = (0 as u32);
__init[93].dev_mask = (((3 as i32)) as u64);
__init[93].wr = (0 as u8);
__init[93].offset = (((33031752 as i32)) as u32);
__init[93].val = (0 as u32);
__init[94].dev_mask = (((3 as i32)) as u64);
__init[94].wr = (0 as u8);
__init[94].offset = (((33031756 as i32)) as u32);
__init[94].val = (0 as u32);
__init[95].dev_mask = (((3 as i32)) as u64);
__init[95].wr = (0 as u8);
__init[95].offset = (((33031760 as i32)) as u32);
__init[95].val = (0 as u32);
__init[96].dev_mask = (((3 as i32)) as u64);
__init[96].wr = (0 as u8);
__init[96].offset = (((33031764 as i32)) as u32);
__init[96].val = (0 as u32);
__init[97].dev_mask = (((3 as i32)) as u64);
__init[97].wr = (0 as u8);
__init[97].offset = (((33031768 as i32)) as u32);
__init[97].val = (0 as u32);
__init[98].dev_mask = (((3 as i32)) as u64);
__init[98].wr = (0 as u8);
__init[98].offset = (((33031772 as i32)) as u32);
__init[98].val = (0 as u32);
__init[99].dev_mask = (((3 as i32)) as u64);
__init[99].wr = (0 as u8);
__init[99].offset = (((33031776 as i32)) as u32);
__init[99].val = (0 as u32);
__init[100].dev_mask = (((3 as i32)) as u64);
__init[100].wr = (0 as u8);
__init[100].offset = (((33031780 as i32)) as u32);
__init[100].val = (0 as u32);
__init[101].dev_mask = (((3 as i32)) as u64);
__init[101].wr = (0 as u8);
__init[101].offset = (((33031784 as i32)) as u32);
__init[101].val = (0 as u32);
__init[102].dev_mask = (((3 as i32)) as u64);
__init[102].wr = (0 as u8);
__init[102].offset = (((33031788 as i32)) as u32);
__init[102].val = (0 as u32);
__init[103].dev_mask = (((3 as i32)) as u64);
__init[103].wr = (0 as u8);
__init[103].offset = (((33031792 as i32)) as u32);
__init[103].val = (0 as u32);
__init[104].dev_mask = (((3 as i32)) as u64);
__init[104].wr = (0 as u8);
__init[104].offset = (((33031808 as i32)) as u32);
__init[104].val = (0 as u32);
__init[105].dev_mask = (((3 as i32)) as u64);
__init[105].wr = (0 as u8);
__init[105].offset = (((33031824 as i32)) as u32);
__init[105].val = (0 as u32);
__init[106].dev_mask = (((3 as i32)) as u64);
__init[106].wr = (0 as u8);
__init[106].offset = (((33031840 as i32)) as u32);
__init[106].val = (0 as u32);
__init[107].dev_mask = (((3 as i32)) as u64);
__init[107].wr = (0 as u8);
__init[107].offset = (((33031844 as i32)) as u32);
__init[107].val = (0 as u32);
__init[108].dev_mask = (((3 as i32)) as u64);
__init[108].wr = (0 as u8);
__init[108].offset = (((33031848 as i32)) as u32);
__init[108].val = (0 as u32);
__init[109].dev_mask = (((3 as i32)) as u64);
__init[109].wr = (0 as u8);
__init[109].offset = (((33031852 as i32)) as u32);
__init[109].val = (0 as u32);
__init[110].dev_mask = (((3 as i32)) as u64);
__init[110].wr = (0 as u8);
__init[110].offset = (((33031856 as i32)) as u32);
__init[110].val = (0 as u32);
__init[111].dev_mask = (((3 as i32)) as u64);
__init[111].wr = (0 as u8);
__init[111].offset = (((33031860 as i32)) as u32);
__init[111].val = (0 as u32);
__init[112].dev_mask = (((3 as i32)) as u64);
__init[112].wr = (0 as u8);
__init[112].offset = (((33031864 as i32)) as u32);
__init[112].val = (0 as u32);
__init[113].dev_mask = (((3 as i32)) as u64);
__init[113].wr = (0 as u8);
__init[113].offset = (((33031868 as i32)) as u32);
__init[113].val = (0 as u32);
__init[114].dev_mask = (((3 as i32)) as u64);
__init[114].wr = (0 as u8);
__init[114].offset = (((33031872 as i32)) as u32);
__init[114].val = (0 as u32);
__init[115].dev_mask = (((3 as i32)) as u64);
__init[115].wr = (0 as u8);
__init[115].offset = (((33031876 as i32)) as u32);
__init[115].val = (0 as u32);
__init[116].dev_mask = (((3 as i32)) as u64);
__init[116].wr = (0 as u8);
__init[116].offset = (((33031880 as i32)) as u32);
__init[116].val = (0 as u32);
__init[117].dev_mask = (((3 as i32)) as u64);
__init[117].wr = (0 as u8);
__init[117].offset = (((33031884 as i32)) as u32);
__init[117].val = (0 as u32);
__init[118].dev_mask = (((3 as i32)) as u64);
__init[118].wr = (0 as u8);
__init[118].offset = (((33031888 as i32)) as u32);
__init[118].val = (0 as u32);
__init[119].dev_mask = (((3 as i32)) as u64);
__init[119].wr = (0 as u8);
__init[119].offset = (((33031892 as i32)) as u32);
__init[119].val = (0 as u32);
__init[120].dev_mask = (((3 as i32)) as u64);
__init[120].wr = (0 as u8);
__init[120].offset = (((33031896 as i32)) as u32);
__init[120].val = (0 as u32);
__init[121].dev_mask = (((3 as i32)) as u64);
__init[121].wr = (0 as u8);
__init[121].offset = (((33031936 as i32)) as u32);
__init[121].val = (0 as u32);
__init[122].dev_mask = (((2 as i32)) as u64);
__init[122].wr = (0 as u8);
__init[122].offset = (((528511040 as i32)) as u32);
__init[122].val = (0 as u32);
__init[123].dev_mask = (((2 as i32)) as u64);
__init[123].wr = (0 as u8);
__init[123].offset = (((33031944 as i32)) as u32);
__init[123].val = (0 as u32);
__init[124].dev_mask = (((2 as i32)) as u64);
__init[124].wr = (0 as u8);
__init[124].offset = (((33031948 as i32)) as u32);
__init[124].val = (0 as u32);
__init[125].dev_mask = (((2 as i32)) as u64);
__init[125].wr = (0 as u8);
__init[125].offset = (((33031952 as i32)) as u32);
__init[125].val = (0 as u32);
__init[126].dev_mask = (((2 as i32)) as u64);
__init[126].wr = (0 as u8);
__init[126].offset = (((33031968 as i32)) as u32);
__init[126].val = (0 as u32);
__init[127].dev_mask = (((2 as i32)) as u64);
__init[127].wr = (0 as u8);
__init[127].offset = (((33031972 as i32)) as u32);
__init[127].val = (0 as u32);
__init[128].dev_mask = (((2 as i32)) as u64);
__init[128].wr = (0 as u8);
__init[128].offset = (((33031984 as i32)) as u32);
__init[128].val = (0 as u32);
__init[129].dev_mask = (((2 as i32)) as u64);
__init[129].wr = (0 as u8);
__init[129].offset = (((33031988 as i32)) as u32);
__init[129].val = (0 as u32);
__init[130].dev_mask = (((2 as i32)) as u64);
__init[130].wr = (0 as u8);
__init[130].offset = (((33032000 as i32)) as u32);
__init[130].val = (0 as u32);
__init } };
    pub static mut syspm_reg_access_seq: [cnss_misc_reg; 13] = unsafe { { let mut __init: [cnss_misc_reg; 13] = core::mem::zeroed();
__init[0].dev_mask = (((1 as i32)) as u64);
__init[0].wr = (0 as u8);
__init[0].offset = (((33038336 as i32)) as u32);
__init[0].val = (0 as u32);
__init[1].dev_mask = (((1 as i32)) as u64);
__init[1].wr = (0 as u8);
__init[1].offset = (((33038340 as i32)) as u32);
__init[1].val = (0 as u32);
__init[2].dev_mask = (((1 as i32)) as u64);
__init[2].wr = (0 as u8);
__init[2].offset = (((33038344 as i32)) as u32);
__init[2].val = (0 as u32);
__init[3].dev_mask = (((1 as i32)) as u64);
__init[3].wr = (0 as u8);
__init[3].offset = (((33038348 as i32)) as u32);
__init[3].val = (0 as u32);
__init[4].dev_mask = (((1 as i32)) as u64);
__init[4].wr = (0 as u8);
__init[4].offset = (((33038348 as i32)) as u32);
__init[4].val = (0 as u32);
__init[5].dev_mask = (((1 as i32)) as u64);
__init[5].wr = (0 as u8);
__init[5].offset = (((33038348 as i32)) as u32);
__init[5].val = (0 as u32);
__init[6].dev_mask = (((1 as i32)) as u64);
__init[6].wr = (0 as u8);
__init[6].offset = (((33038348 as i32)) as u32);
__init[6].val = (0 as u32);
__init[7].dev_mask = (((1 as i32)) as u64);
__init[7].wr = (0 as u8);
__init[7].offset = (((33038348 as i32)) as u32);
__init[7].val = (0 as u32);
__init[8].dev_mask = (((1 as i32)) as u64);
__init[8].wr = (0 as u8);
__init[8].offset = (((33038348 as i32)) as u32);
__init[8].val = (0 as u32);
__init[9].dev_mask = (((1 as i32)) as u64);
__init[9].wr = (0 as u8);
__init[9].offset = (((33038348 as i32)) as u32);
__init[9].val = (0 as u32);
__init[10].dev_mask = (((1 as i32)) as u64);
__init[10].wr = (0 as u8);
__init[10].offset = (((33038348 as i32)) as u32);
__init[10].val = (0 as u32);
__init[11].dev_mask = (((1 as i32)) as u64);
__init[11].wr = (0 as u8);
__init[11].offset = (((33038348 as i32)) as u32);
__init[11].val = (0 as u32);
__init[12].dev_mask = (((1 as i32)) as u64);
__init[12].wr = (0 as u8);
__init[12].offset = (((33038348 as i32)) as u32);
__init[12].val = (0 as u32);
__init } };
    pub static mut print_optimize: cnss_print_optimize = unsafe { core::mem::zeroed() };
    pub static mut cnss_pm_domain: dev_pm_domain = unsafe { { let mut __init: dev_pm_domain = core::mem::zeroed();
__init.ops.suspend = Some(cnss_pci_suspend);
__init.ops.resume = Some(cnss_pci_resume);
__init.ops.freeze = Some(cnss_pci_suspend);
__init.ops.thaw = Some(cnss_pci_resume);
__init.ops.poweroff = Some(cnss_pci_suspend);
__init.ops.restore = Some(cnss_pci_resume);
__init.ops.suspend_noirq = Some(cnss_pci_suspend_noirq);
__init.ops.resume_noirq = Some(cnss_pci_resume_noirq);
__init.ops.freeze_noirq = Some(cnss_pci_suspend_noirq);
__init.ops.thaw_noirq = Some(cnss_pci_resume_noirq);
__init.ops.poweroff_noirq = Some(cnss_pci_suspend_noirq);
__init.ops.restore_noirq = Some(cnss_pci_resume_noirq);
__init.ops.runtime_suspend = Some(cnss_pci_runtime_suspend);
__init.ops.runtime_resume = Some(cnss_pci_runtime_resume);
__init.ops.runtime_idle = Some(cnss_pci_runtime_idle);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cnss_pci_id_table: [pci_device_id; 11] = unsafe { { let mut __init: [pci_device_id; 11] = core::mem::zeroed();
__init[0].vendor = (((5772 as i32)) as u32);
__init[0].device = (((62 as i32)) as u32);
__init[0].subvendor = (((!((0 as i32)))) as u32);
__init[0].subdevice = (((!((0 as i32)))) as u32);
__init[1].vendor = (((6091 as i32)) as u32);
__init[1].device = (((4352 as i32)) as u32);
__init[1].subvendor = (((!((0 as i32)))) as u32);
__init[1].subdevice = (((!((0 as i32)))) as u32);
__init[2].vendor = (((6091 as i32)) as u32);
__init[2].device = (((4353 as i32)) as u32);
__init[2].subvendor = (((!((0 as i32)))) as u32);
__init[2].subdevice = (((!((0 as i32)))) as u32);
__init[3].vendor = (((6091 as i32)) as u32);
__init[3].device = (((4354 as i32)) as u32);
__init[3].subvendor = (((!((0 as i32)))) as u32);
__init[3].subdevice = (((!((0 as i32)))) as u32);
__init[4].vendor = (((6091 as i32)) as u32);
__init[4].device = (((4355 as i32)) as u32);
__init[4].subvendor = (((!((0 as i32)))) as u32);
__init[4].subdevice = (((!((0 as i32)))) as u32);
__init[5].vendor = (((6091 as i32)) as u32);
__init[5].device = (((4359 as i32)) as u32);
__init[5].subvendor = (((!((0 as i32)))) as u32);
__init[5].subdevice = (((!((0 as i32)))) as u32);
__init[6].vendor = (((6091 as i32)) as u32);
__init[6].device = (((4362 as i32)) as u32);
__init[6].subvendor = (((!((0 as i32)))) as u32);
__init[6].subdevice = (((!((0 as i32)))) as u32);
__init[7].vendor = (((6091 as i32)) as u32);
__init[7].device = (((4366 as i32)) as u32);
__init[7].subvendor = (((!((0 as i32)))) as u32);
__init[7].subdevice = (((!((0 as i32)))) as u32);
__init[8].vendor = (((6091 as i32)) as u32);
__init[8].device = (((4370 as i32)) as u32);
__init[8].subvendor = (((!((0 as i32)))) as u32);
__init[8].subdevice = (((!((0 as i32)))) as u32);
__init[9].vendor = (((6091 as i32)) as u32);
__init[9].device = (((4369 as i32)) as u32);
__init[9].subvendor = (((!((0 as i32)))) as u32);
__init[9].subdevice = (((!((0 as i32)))) as u32);
__init[10].vendor = (0 as u32);
__init } };
    pub static cnss_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(cnss_pci_suspend);
__init.resume = Some(cnss_pci_resume);
__init.freeze = Some(cnss_pci_suspend);
__init.thaw = Some(cnss_pci_resume);
__init.poweroff = Some(cnss_pci_suspend);
__init.restore = Some(cnss_pci_resume);
__init.suspend_late = Some(cnss_pci_suspend_late);
__init.resume_early = Some(cnss_pci_resume_early);
__init.freeze_late = Some(cnss_pci_suspend_late);
__init.thaw_early = Some(cnss_pci_resume_early);
__init.poweroff_late = Some(cnss_pci_suspend_late);
__init.restore_early = Some(cnss_pci_resume_early);
__init.suspend_noirq = Some(cnss_pci_suspend_noirq);
__init.resume_noirq = Some(cnss_pci_resume_noirq);
__init.freeze_noirq = Some(cnss_pci_suspend_noirq);
__init.thaw_noirq = Some(cnss_pci_resume_noirq);
__init.poweroff_noirq = Some(cnss_pci_suspend_noirq);
__init.restore_noirq = Some(cnss_pci_resume_noirq);
__init.runtime_suspend = Some(cnss_pci_runtime_suspend);
__init.runtime_resume = Some(cnss_pci_runtime_resume);
__init.runtime_idle = Some(cnss_pci_runtime_idle);
__init } };
    pub static cnss_pci_err_handler: pci_error_handlers = unsafe { { let mut __init: pci_error_handlers = core::mem::zeroed();
__init.error_detected = Some(cnss_pci_error_detected);
__init } };
    pub static mut cnss_pci_driver: pci_driver = unsafe { { let mut __init: pci_driver = core::mem::zeroed();
__init.name = ((b"cnss_pci\0".as_ptr()) as *const u8);
__init.id_table = (((&raw const (cnss_pci_id_table))) as *const pci_device_id);
__init.probe = Some(cnss_pci_probe);
__init.remove = Some(cnss_pci_remove);
__init.driver.pm = (((&raw const (cnss_pm_ops))) as *const dev_pm_ops);
__init.err_handler = (((&raw const (cnss_pci_err_handler))) as *const pci_error_handlers);
__init } };
}
use __globals::cnss_driver_registered;
use __globals::pci_link_down_lock;
use __globals::pci_reg_window_lock;
use __globals::time_sync_lock;
use __globals::cnss_mhi_channels;
use __globals::cnss_mhi_channels_no_diag;
use __globals::cnss_mhi_channels_genoa;
use __globals::cnss_mhi_events;
use __globals::cnss_mhi_config_no_diag;
use __globals::cnss_mhi_config_default;
use __globals::cnss_mhi_config_genoa;
use __globals::cnss_mhi_config_no_satellite;
use __globals::ce_src;
use __globals::ce_dst;
use __globals::ce_cmn;
use __globals::qdss_csr;
use __globals::pci_scratch;
use __globals::pci_bhi_debug;
use __globals::wcss_reg_access_seq;
use __globals::pcie_reg_access_seq;
use __globals::wlaon_reg_access_seq;
use __globals::syspm_reg_access_seq;
use __globals::print_optimize;
use __globals::cnss_pm_domain;
use __globals::cnss_pci_id_table;
use __globals::cnss_pm_ops;
use __globals::cnss_pci_err_handler;
use __globals::cnss_pci_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_cnss2__pci__cnss_pci_id_table\n.set __mod_device_table__kmod_cnss2__pci__cnss_pci_id_table, cnss_pci_id_table\n.type __mod_device_table__kmod_cnss2__pci__cnss_pci_id_table, %object\n.size __mod_device_table__kmod_cnss2__pci__cnss_pci_id_table, 440");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_request_bus_bandwidth: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_request_bus_bandwidth ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_link_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_link_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_get_reg_dump: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_get_reg_dump ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_is_device_down: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_is_device_down ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_lock_reg_window: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_lock_reg_window ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_unlock_reg_window: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_unlock_reg_window ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_pci_slot: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_pci_slot ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_is_drv_connected: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_is_drv_connected ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_register_driver: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_register_driver ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_unregister_driver: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_unregister_driver ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_wlan_pm_control: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_wlan_pm_control ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_auto_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_auto_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_auto_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_auto_resume ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_force_wake_request_sync: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_force_wake_request_sync ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_force_wake_request: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_force_wake_request ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_is_device_awake: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_is_device_awake ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_force_wake_release: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_force_wake_release ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_send_buffer_to_afcmem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_send_buffer_to_afcmem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_reset_afcmem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_reset_afcmem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_pci_get_iova_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_pci_get_iova_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_smmu_s1_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_smmu_s1_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_smmu_get_domain: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_smmu_get_domain ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_smmu_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_smmu_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_smmu_unmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_smmu_unmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_soc_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_soc_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_user_msi_assignment: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_user_msi_assignment ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_msi_irq: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_msi_irq ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_is_one_msi: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_is_one_msi ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cnss_get_msi_address: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cnss_get_msi_address ; .previous");

// source line 979
#[inline(always)]
unsafe extern "C" fn __cnss_start_rddm_timer(mut pci_priv: *mut cnss_pci_data, mut func: *const u8, mut line: i32) {
    let mut ret: i32 = mod_timer((((&raw mut (*(pci_priv)).dev_rddm_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32)))));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_start_rddm_timer\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start RDDM timer @%s(%d), ret %d\n\0".as_ptr()) as *mut u8), func, line, ret);
}

// source line 990
#[inline(always)]
unsafe extern "C" fn __cnss_del_rddm_timer(mut pci_priv: *mut cnss_pci_data, mut func: *const u8, mut line: i32) -> i32 {
    let mut ret: i32 = cnss_timer_delete((((&raw mut (*(pci_priv)).dev_rddm_timer)) as *mut timer_list));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_del_rddm_timer\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Delete RDDM timer @%s(%d), ret %d\n\0".as_ptr()) as *mut u8), func, line, ret);
    return ret;
}

// source line 1012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_start_xdump_timer(mut pci_priv: *mut cnss_pci_data) {
    __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_start_xdump_timer\0".as_ptr()) as *const u8), (1014 as i32));
    return;
}

// source line 1018
unsafe extern "C" fn cnss_mhi_debug_reg_dump(mut pci_priv: *mut cnss_pci_data) {
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    mhi_debug_reg_dump((*(pci_priv)).mhi_ctrl);
}

// source line 1026
unsafe extern "C" fn cnss_mhi_scan_rddm_cookie(mut pci_priv: *mut cnss_pci_data, mut cookie: u32) -> bool {
    return mhi_scan_rddm_cookie((*(pci_priv)).mhi_ctrl, cookie);
}

// source line 1032
unsafe extern "C" fn cnss_mhi_pm_fast_suspend(mut pci_priv: *mut cnss_pci_data, mut notify_clients: bool) -> i32 {
    return mhi_pm_fast_suspend((*(pci_priv)).mhi_ctrl, notify_clients);
}

// source line 1038
unsafe extern "C" fn cnss_mhi_pm_fast_resume(mut pci_priv: *mut cnss_pci_data, mut notify_clients: bool) -> i32 {
    return mhi_pm_fast_resume((*(pci_priv)).mhi_ctrl, notify_clients);
}

// source line 1044
unsafe extern "C" fn cnss_mhi_set_m2_timeout_ms(mut pci_priv: *mut cnss_pci_data, mut timeout: u32) {
    mhi_set_m2_timeout_ms((*(pci_priv)).mhi_ctrl, timeout);
    return;
}

// source line 1050
unsafe extern "C" fn cnss_mhi_device_get_sync_atomic(mut pci_priv: *mut cnss_pci_data, mut timeout_us: i32, mut in_panic: bool) -> i32 {
    return mhi_device_get_sync_atomic((*((*(pci_priv)).mhi_ctrl)).mhi_dev, timeout_us, in_panic);
}

// source line 1066
unsafe extern "C" fn cnss_mhi_controller_set_bw_scale_cb(mut pci_priv: *mut cnss_pci_data, mut cb: Option<unsafe extern "C" fn(*mut mhi_controller, *mut mhi_link_info) -> i32>) {
    mhi_controller_set_bw_scale_cb((*(pci_priv)).mhi_ctrl, cb);
}

// source line 1073
unsafe extern "C" fn cnss_mhi_force_reset(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = cnss_pci_check_link_status(pci_priv);
    if (ret) != 0 {
        return ret;
    }
    return mhi_force_reset((*(pci_priv)).mhi_ctrl);
}

// source line 1084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_mhi_controller_set_base(mut pci_priv: *mut cnss_pci_data, mut base: u64) {
    mhi_controller_set_base((*(pci_priv)).mhi_ctrl, base);
    return;
}

// source line 1149
unsafe extern "C" fn cnss_mhi_process_sfr(mut rddm_image: *mut image_info, mut info: *mut file_info) {
    let mut mhi_buf: *mut mhi_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_buf);
    let mut sfr_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut file_offset: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut file_size: u32 = 0 as u32;
    let mut rem_seg_len: u32 = 0 as u32;
    let mut seg_idx: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        mhi_buf = (*(rddm_image)).mhi_buf;
        file_offset = (*(info)).file_offset;
        file_size = (*(info)).file_size;
        rem_seg_len = (*(info)).rem_seg_len;
        seg_idx = (*(info)).seg_idx;
        sfr_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((file_size).wrapping_add((((1 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((file_size).wrapping_add((((1 as i32)) as u32)))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(sfr_buf).is_null())) {
            return;
        }
        '__kf_loop_1: while (file_size) != 0 {
            if (!((rem_seg_len) != 0)) {
                file_offset = ((((*(mhi_buf).wrapping_offset((seg_idx) as isize))).buf) as *mut u8);
                if ((((file_size) as u64)) > (((*(mhi_buf).wrapping_offset((seg_idx) as isize))).len)) {
                    rem_seg_len = ((((*(mhi_buf).wrapping_offset((seg_idx) as isize))).len) as u32);
                } else {
                    rem_seg_len = file_size;
                }
            }
            if ((file_size) <= (rem_seg_len)) {
                memcpy(((sfr_buf) as *mut core::ffi::c_void), ((file_offset) as *const core::ffi::c_void), ((file_size) as u64));
                break '__kf_loop_1;
            }
            memcpy(((sfr_buf) as *mut core::ffi::c_void), ((file_offset) as *const core::ffi::c_void), ((rem_seg_len) as u64));
            { let __old = sfr_buf; let __nv = __old.wrapping_offset((rem_seg_len) as isize); sfr_buf = __nv; __nv };
            { let __old = file_size; let __nv = __old.wrapping_sub(rem_seg_len); file_size = __nv; __nv };
            rem_seg_len = (0 as u32);
            { let __old = seg_idx; let __nv = (__old).wrapping_add(1); seg_idx = __nv; __old };
            if ((seg_idx) == ((*(rddm_image)).entries)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_process_sfr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"invalid size for SFR file\n\0".as_ptr()) as *mut u8));
                break '__lbl_err;
            }
        }
        (*(sfr_buf).wrapping_offset(((*(info)).file_size) as isize)) = (0 as u8);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_process_sfr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%s\n\0".as_ptr()) as *mut u8), sfr_buf);
    } // label: err
    kfree(((sfr_buf) as *const core::ffi::c_void));
}

// source line 1195
unsafe extern "C" fn cnss_mhi_find_next_file_offset(mut rddm_image: *mut image_info, mut info: *mut file_info, mut table_info: *mut rddm_table_info) -> i32 {
    let mut mhi_buf: *mut mhi_buf = (*(rddm_image)).mhi_buf;
    if (((((*(info)).rem_seg_len) as u64)) >= ((*(table_info)).size)) {
        { let __lp = ((&raw mut (*(info)).file_offset)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((*(table_info)).size) as isize); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(info)).rem_seg_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((*(table_info)).size) as u32)); *__lp = __nv; __nv };
        return (0 as i32);
    }
    (*(info)).file_size = (((((*(table_info)).size).wrapping_sub((((*(info)).rem_seg_len) as u64)))) as u32);
    (*(info)).rem_seg_len = (0 as u32);
    '__kf_loop_1: while ((*(info)).file_size) != 0 {
        { let __lp = ((&raw mut (*(info)).seg_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(info)).seg_idx) == ((*(rddm_image)).entries)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_find_next_file_offset\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"invalid size for file %s\n\0".as_ptr()) as *mut u8), (((&raw mut (*(table_info)).file_name)) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(info)).file_size) as u64)) > (((*(mhi_buf).wrapping_offset(((*(info)).seg_idx) as isize))).len)) {
            { let __lp = ((&raw mut (*(info)).file_size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((*(mhi_buf).wrapping_offset(((*(info)).seg_idx) as isize))).len) as u32)); *__lp = __nv; __nv };
        } else {
            (*(info)).file_offset = (((((((*(mhi_buf).wrapping_offset(((*(info)).seg_idx) as isize))).buf) as *mut u8).wrapping_offset(((*(info)).file_size) as isize) as *mut core::ffi::c_void)) as *mut u8);
            (*(info)).rem_seg_len = ((((((*(mhi_buf).wrapping_offset(((*(info)).seg_idx) as isize))).len).wrapping_sub((((*(info)).file_size) as u64)))) as u32);
            (*(info)).file_size = (0 as u32);
        }
    }
    return (0 as i32);
}

// source line 1231
unsafe extern "C" fn cnss_mhi_dump_sfr(mut pci_priv: *mut cnss_pci_data) {
    let mut rddm_image: *mut image_info = (*((*(pci_priv)).mhi_ctrl)).rddm_image;
    let mut mhi_buf: *mut mhi_buf = (*(rddm_image)).mhi_buf;
    let mut rddm_header: *mut rddm_header = (((*(mhi_buf)).buf) as *mut rddm_header);
    let mut table_info: *mut rddm_table_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rddm_table_info);
    let mut info: file_info = core::mem::zeroed::<file_info>();
    let mut table_size: u32 = 0 as u32;
    let mut n: u32 = 0 as u32;
    memset((((((&raw mut (info))) as *mut file_info)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (((((((*(rddm_header)).header_size) as u64)) > ((776u64)))) || ((((*(rddm_header)).header_size) < ((((8 as i32)) as u32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_dump_sfr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"invalid reported header size %u\n\0".as_ptr()) as *mut u8), (*(rddm_header)).header_size);
        return;
    }
    table_size = (({ let __a: u64 = (((((*(rddm_header)).header_size).wrapping_sub((((8 as i32)) as u32)))) as u64); let __b: u64 = (64u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if (!((table_size) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_dump_sfr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"invalid rddm table size %u\n\0".as_ptr()) as *mut u8), table_size);
        return;
    }
    (info).file_offset = (((rddm_header) as *mut u8)).wrapping_offset(((*(rddm_header)).header_size) as isize);
    (info).rem_seg_len = ((((((*(mhi_buf).wrapping_offset(((0 as i32)) as isize))).len).wrapping_sub((((*(rddm_header)).header_size) as u64)))) as u32);
    {
        n = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }; }
            if !(((n) < (table_size))) { break '__kf_loop_1; }
            table_info = (((((((&raw mut (*(rddm_header)).table_info)) as *mut rddm_table_info)).wrapping_offset((n) as isize))) as *mut rddm_table_info);
            if (!((strcmp((((((&raw mut (*(table_info)).file_name)) as *mut u8)) as *const u8), ((b"Q6-SFR.bin\0".as_ptr()) as *const u8))) != 0)) {
                (info).file_size = (((*(table_info)).size) as u32);
                cnss_mhi_process_sfr(rddm_image, (((&raw mut (info))) as *mut file_info));
                return;
            }
            if (cnss_mhi_find_next_file_offset(rddm_image, (((&raw mut (info))) as *mut file_info), table_info)) != 0 {
                return;
            }
        }
    }
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_controller_set_base(mut pci_priv: *mut cnss_pci_data) {
    match (((*(pci_priv)).device_id) as i128) {
        4366 | 4359 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_controller_set_base\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Remove MHI satellite configuration\n\0".as_ptr()) as *mut u8));
    cnss_mhi_controller_set_base(pci_priv, (0 as u64));
    return;
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_register_iommu_fault_handler_irq(mut pci_priv: *mut cnss_pci_data) {
}

// source line 1359
#[inline(always)]
unsafe extern "C" fn cnss_unregister_iommu_fault_handler(mut pci_priv: *mut cnss_pci_data) {
}

// source line 1364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_check_link_status(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut device_id: u16 = 0 as u16;
    let mut mismatch_count: i32 = 0 as i32;
    if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_link_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%ps: PCIe link is in suspend state\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
        return ((13 as i32)).wrapping_neg();
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_link_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"%ps: PCIe link is down\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
        return ((5 as i32)).wrapping_neg();
    }
    pci_read_config_word((((*(pci_priv)).pci_dev) as *const pci_dev), (2 as i32), (((&raw mut (device_id))) as *mut u16));
    if ((((device_id) as u32)) != ((*(pci_priv)).device_id)) {
        mismatch_count = atomic_inc_return((((&raw mut (*(pci_priv)).id_mismatch_cnt)) as *mut atomic_t));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_link_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: %ps: PCI device ID mismatch(%d), link possibly down, current read ID: 0x%x, record ID: 0x%x\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void), mismatch_count, ((device_id) as i32), (*(pci_priv)).device_id);
        if ((mismatch_count) == ((1 as i32))) {
            cnss_pci_link_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
        }
        return ((5 as i32)).wrapping_neg();
    }
    atomic_set((((&raw mut (*(pci_priv)).id_mismatch_cnt)) as *mut atomic_t), (0 as i32));
    return (0 as i32);
}

// source line 1402
unsafe extern "C" fn cnss_pci_select_window(mut pci_priv: *mut cnss_pci_data, mut offset: u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut window: u32 = ((((offset) >> (((19 as i32)) as u32))) & ((((63 as i32)) as u32)));
    let mut window_enable: u32 = (((((1073741824 as i32)) as u32)) | (window));
    let mut val: u32 = 0 as u32;
    if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
        window_enable = (((2147483648 as u32)) | (window));
    }
    if (((*(plat_priv)).device_id) == ((((4366 as i32)) as u64))) {
        writel_relaxed(window_enable, ((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        if (((*(plat_priv)).device_id) == ((((4370 as i32)) as u64))) {
            writel_relaxed(window_enable, ((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        } else {
            if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                writel_relaxed(window_enable, ((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            } else {
                writel_relaxed(window_enable, ((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12556 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            }
        }
    }
    if ((window) != ((*(pci_priv)).remap_window)) {
        (*(pci_priv)).remap_window = window;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_select_window\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Config PCIe remap window register to 0x%x\n\0".as_ptr()) as *mut u8), window_enable);
    }
    if (((*(plat_priv)).device_id) == ((((4366 as i32)) as u64))) {
        val = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } else {
        if (((*(plat_priv)).device_id) == ((((4370 as i32)) as u64))) {
            val = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        } else {
            if (((*(plat_priv)).device_id) == ((((4369 as i32)) as u64))) {
                val = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12920 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            } else {
                val = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((12556 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            }
        }
    }
    if ((val) != (window_enable)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_select_window\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to config window register to 0x%x, current value: 0x%x\n\0".as_ptr()) as *mut u8), window_enable, val);
        if (((!((cnss_pci_check_link_status(pci_priv)) != 0))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_select_window\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (1452 as i32));
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
            return ((5 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_reg_read(mut pci_priv: *mut cnss_pci_data, mut offset: u32, mut val: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut in_panic: bool = false;
    let mut _flags: u64 = 0 as u64;
    '__lbl_out: {
        plat_priv = (*(pci_priv)).plat_priv;
        if (((!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0))) && ((!({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } })))) {
            ret = cnss_pci_check_link_status(pci_priv);
            if (ret) != 0 {
                return ret;
            }
        }
        if (((((((*((*(pci_priv)).pci_dev)).device) as i32)) == ((62 as i32)))) || (((offset) < ((((524288 as i32)) as u32))))) {
            (*(val)) = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            return (0 as i32);
        }
        in_panic = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0;
        if (!(in_panic)) {
            spin_lock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
        }
        ret = cnss_pci_select_window(pci_priv, offset);
        if (ret) != 0 {
            break '__lbl_out;
        }
        (*(val)) = readl_relaxed((((((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((524288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((offset) & ((((524287 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    } // label: out
    if (!(in_panic)) {
        spin_unlock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
    }
    return ret;
    0 as i32
}

// source line 1500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_reg_write(mut pci_priv: *mut cnss_pci_data, mut offset: u32, mut val: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut in_panic: bool = false;
    let mut _flags: u64 = 0 as u64;
    '__lbl_out: {
        plat_priv = (*(pci_priv)).plat_priv;
        if (((!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0))) && ((!({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } })))) {
            ret = cnss_pci_check_link_status(pci_priv);
            if (ret) != 0 {
                return ret;
            }
        }
        if (((((((*((*(pci_priv)).pci_dev)).device) as i32)) == ((62 as i32)))) || (((offset) < ((((524288 as i32)) as u32))))) {
            writel_relaxed(val, ((((((*(pci_priv)).bar) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            return (0 as i32);
        }
        in_panic = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0;
        if (!(in_panic)) {
            spin_lock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
        }
        ret = cnss_pci_select_window(pci_priv, offset);
        if (ret) != 0 {
            break '__lbl_out;
        }
        writel_relaxed(val, (((((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((524288 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((offset) & ((((524287 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } // label: out
    if (!(in_panic)) {
        spin_unlock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
    }
    return ret;
    0 as i32
}

// source line 1538
unsafe extern "C" fn cnss_pci_force_wake_get(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut ret: i32 = cnss_pci_force_wake_request_sync(dev, (60000 as i32));
    if (ret) != 0 {
        if ((ret) != (((11 as i32)).wrapping_neg())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_wake_get\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request force wake\n\0".as_ptr()) as *mut u8));
        }
        return ret;
    }
    if ((cnss_pci_is_device_awake(dev)) != ((1 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_wake_get\0".as_ptr()) as *const u8), (((4 as i32)) as u32), (((4 as i32)) as u32), ((b"MHI not in M0, while reg still accessible\n\0".as_ptr()) as *mut u8));
    }
    return (0 as i32);
}

// source line 1561
unsafe extern "C" fn cnss_pci_force_wake_put(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut ret: i32 = cnss_pci_force_wake_release(dev);
    if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_wake_put\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to release force wake\n\0".as_ptr()) as *mut u8));
    }
    return ret;
}

// source line 1584
unsafe extern "C" fn cnss_setup_bus_bandwidth(mut plat_priv: *mut cnss_plat_data, mut bw: u32, mut save: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut bus_bw_info: *mut cnss_bus_bw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_bus_bw_info);
    if (!((((*(plat_priv)).icc).path_count) != 0)) {
        return ((95 as i32)).wrapping_neg();
    }
    if ((bw) >= (((*(plat_priv)).icc).bus_bw_cfg_count)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_bus_bandwidth\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid bus bandwidth Type: %d\0".as_ptr()) as *mut u8), bw);
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_bus_bandwidth\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Bandwidth vote to %d, save %d\n\0".as_ptr()) as *mut u8), bw, ((save) as i32));
    {
        bus_bw_info = { {
}
((((((((*((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cnss_bus_bw_info = { {
}
(((((((((*(bus_bw_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_bus_bw_info) }; bus_bw_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(bus_bw_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(plat_priv)).icc).list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ret = icc_set_bw((*(bus_bw_info)).icc_path, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).peak_bw);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_setup_bus_bandwidth\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Could not set BW Cfg: %d, err = %d ICC Path: %s Val: %d %d\n\0".as_ptr()) as *mut u8), bw, ret, (*(bus_bw_info)).icc_name, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).avg_bw, ((*((*(bus_bw_info)).cfg_table).wrapping_offset((bw) as isize))).peak_bw);
                break '__kf_loop_1;
            }
        }
    }
    if ((((ret) == ((0 as i32)))) && ((((save) as i32)) != 0)) {
        ((*(plat_priv)).icc).current_bw_vote = ((bw) as i32);
    }
    return ret;
}

// source line 1617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_request_bus_bandwidth(mut dev: *mut device, mut bandwidth: i32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv(dev);
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((bandwidth) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return cnss_setup_bus_bandwidth(plat_priv, ((bandwidth) as u32), ((1 as i32)) != 0);
}

// source line 1643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_debug_reg_read(mut pci_priv: *mut cnss_pci_data, mut offset: u32, mut val: *mut u32, mut raw_access: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut do_force_wake_put: bool = false;
    '__lbl_out: {
        '__lbl_runtime_pm_put: {
            '__lbl_force_wake_put: {
                ret = (0 as i32);
                do_force_wake_put = ((1 as i32)) != 0;
                if raw_access {
                    ret = cnss_pci_reg_read(pci_priv, offset, val);
                    break '__lbl_out;
                }
                ret = cnss_pci_is_device_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
                if (ret) != 0 {
                    break '__lbl_out;
                }
                ret = cnss_pci_pm_runtime_get_sync(pci_priv, (0 as u32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_runtime_pm_put;
                }
                ret = cnss_pci_force_wake_get(pci_priv);
                if (ret) != 0 {
                    do_force_wake_put = ((0 as i32)) != 0;
                }
                ret = cnss_pci_reg_read(pci_priv, offset, val);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_debug_reg_read\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read register offset 0x%x, err = %d\n\0".as_ptr()) as *mut u8), offset, ret);
                    break '__lbl_force_wake_put;
                }
            } // label: force_wake_put
            if do_force_wake_put {
                cnss_pci_force_wake_put(pci_priv);
            }
        } // label: runtime_pm_put
        cnss_pci_pm_runtime_mark_last_busy(pci_priv);
        cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 1683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_debug_reg_write(mut pci_priv: *mut cnss_pci_data, mut offset: u32, mut val: u32, mut raw_access: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut do_force_wake_put: bool = false;
    '__lbl_out: {
        '__lbl_runtime_pm_put: {
            '__lbl_force_wake_put: {
                ret = (0 as i32);
                do_force_wake_put = ((1 as i32)) != 0;
                if raw_access {
                    ret = cnss_pci_reg_write(pci_priv, offset, val);
                    break '__lbl_out;
                }
                ret = cnss_pci_is_device_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
                if (ret) != 0 {
                    break '__lbl_out;
                }
                ret = cnss_pci_pm_runtime_get_sync(pci_priv, (0 as u32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_runtime_pm_put;
                }
                ret = cnss_pci_force_wake_get(pci_priv);
                if (ret) != 0 {
                    do_force_wake_put = ((0 as i32)) != 0;
                }
                ret = cnss_pci_reg_write(pci_priv, offset, val);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_debug_reg_write\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write 0x%x to register offset 0x%x, err = %d\n\0".as_ptr()) as *mut u8), val, offset, ret);
                    break '__lbl_force_wake_put;
                }
            } // label: force_wake_put
            if do_force_wake_put {
                cnss_pci_force_wake_put(pci_priv);
            }
        } // label: runtime_pm_put
        cnss_pci_pm_runtime_mark_last_busy(pci_priv);
        cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 1724
unsafe extern "C" fn cnss_set_pci_config_space(mut pci_priv: *mut cnss_pci_data, mut save: bool) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut link_down_or_recovery: bool = false;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    link_down_or_recovery = ((((((*(pci_priv)).pci_link_down_ind) as i32)) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0));
    if save {
        if link_down_or_recovery {
            (*(pci_priv)).saved_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_saved_state);
        } else {
            pci_save_state(pci_dev);
            (*(pci_priv)).saved_state = pci_store_saved_state(pci_dev);
        }
    } else {
        if link_down_or_recovery {
            pci_load_saved_state(pci_dev, (*(pci_priv)).default_state);
            pci_restore_state(pci_dev);
        } else {
            if !((*(pci_priv)).saved_state).is_null() {
                pci_load_and_free_saved_state(pci_dev, (((&raw mut (*(pci_priv)).saved_state)) as *mut *mut pci_saved_state));
                pci_restore_state(pci_dev);
            }
        }
    }
    return (0 as i32);
}

// source line 1763
unsafe extern "C" fn cnss_update_supported_link_info(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut root_port: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut root_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(pci_priv)).device_id) != ((((4359 as i32)) as u32))) {
        return ret;
    }
    plat_priv = (*(pci_priv)).plat_priv;
    root_port = pcie_find_root_port((*(pci_priv)).pci_dev);
    if (!(!(root_port).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_supported_link_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCIe root port is null\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    root_of_node = ((*(root_port)).dev).of_node;
    if ((!(root_of_node).is_null()) && (!((*(root_of_node)).parent).is_null())) {
        ret = of_property_read_u32((((*(root_of_node)).parent) as *const device_node), ((b"qcom,target-link-speed\0".as_ptr()) as *const u8), (((&raw mut (*(plat_priv)).supported_link_speed)) as *mut u32));
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_update_supported_link_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Supported PCIe Link Speed: %d\n\0".as_ptr()) as *mut u8), (*(plat_priv)).supported_link_speed);
        } else {
            (*(plat_priv)).supported_link_speed = (0 as u32);
        }
    }
    return ret;
}

// source line 1799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_link_status(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut link_status: u16 = 0 as u16;
    let mut ret: i32 = pcie_capability_read_word((*(pci_priv)).pci_dev, (18 as i32), (((&raw mut (link_status))) as *mut u16));
    if (ret) != 0 {
        return ret;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_link_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get PCI link status register: %u\n\0".as_ptr()) as *mut u8), ((link_status) as i32));
    (*(pci_priv)).def_link_speed = ((((((link_status) as i32)) & ((15 as i32)))) as u16);
    (*(pci_priv)).def_link_width = ((((((((link_status) as i32)) & ((1008 as i32)))) >> (((4 as i32)) as u32))) as u16);
    (*(pci_priv)).cur_link_speed = (*(pci_priv)).def_link_speed;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_link_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Default PCI link speed is 0x%x, link width is 0x%x\n\0".as_ptr()) as *mut u8), (((*(pci_priv)).def_link_speed) as i32), (((*(pci_priv)).def_link_width) as i32));
    return (0 as i32);
}

// source line 1822
unsafe extern "C" fn cnss_pci_soc_scratch_reg_dump(mut pci_priv: *mut cnss_pci_data) {
    let mut reg_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_soc_scratch_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump SOC Scratch registers\n\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*((((&raw mut (pci_scratch))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_2; }
            reg_offset = ((*((((&raw mut (pci_scratch))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset;
            if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut (val))) as *mut u32))) != 0 {
                return;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_soc_scratch_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCIE_SOC_REG_%s = 0x%x\n\0".as_ptr()) as *mut u8), ((*((((&raw mut (pci_scratch))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, val);
        }
    }
}

// source line 1857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_soc_reset_cause_reg_dump(mut pci_priv: *mut cnss_pci_data) {
    let mut val: u32 = 0 as u32;
    match (((*(pci_priv)).device_id) as i128) {
        4366 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_soc_reset_cause_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump SOC Reset Cause registers\n\0".as_ptr()) as *mut u8));
    if (cnss_pci_reg_read(pci_priv, (((33031688 as i32)) as u32), (((&raw mut (val))) as *mut u32))) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_soc_reset_cause_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAON_SOC_RESET_CAUSE_SHADOW_REG = 0x%x\n\0".as_ptr()) as *mut u8), val);
}

// source line 1885
unsafe extern "C" fn cnss_pci_bhi_debug_reg_dump(mut pci_priv: *mut cnss_pci_data) {
    let mut reg_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    match (((*(pci_priv)).device_id) as i128) {
        4366 | 4369 | 4370 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_bhi_debug_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump PCIE BHIE DEBUG registers\n\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*((((&raw mut (pci_bhi_debug))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_2; }
            reg_offset = ((*((((&raw mut (pci_bhi_debug))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset;
            if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut (val))) as *mut u32))) != 0 {
                return;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_bhi_debug_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCIE__%s = 0x%x\n\0".as_ptr()) as *mut u8), ((*((((&raw mut (pci_bhi_debug))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, val);
        }
    }
}

// source line 1913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_suspend_pci_link(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(pci_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_suspend_pci_link\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"PCI link is already suspended\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        pci_clear_master((*(pci_priv)).pci_dev);
        ret = cnss_set_pci_config_space(pci_priv, ((1 as i32)) != 0);
        if (ret) != 0 {
            break '__lbl_out;
        }
        pci_disable_device((*(pci_priv)).pci_dev);
        if (((((*((*(pci_priv)).pci_dev)).device) as i32)) != ((62 as i32))) {
            ret = pci_set_power_state((*(pci_priv)).pci_dev, (3 as i32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_suspend_pci_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set D3Hot, err =  %d\n\0".as_ptr()) as *mut u8), ret);
            }
        }
        (*(pci_priv)).drv_connected_last = (0 as u8);
        ret = cnss_set_pci_pwrctrl(pci_priv, ((0 as i32)) != 0);
        if (ret) != 0 {
            (*(pci_priv)).pci_link_state = (0 as u8);
            break '__lbl_out;
        }
        ret = cnss_set_pci_link(pci_priv, ((0 as i32)) != 0);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_suspend_pci_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set pci link down, ret = %d\n\0".as_ptr()) as *mut u8), ret);
        }
        (*(pci_priv)).pci_link_state = (0 as u8);
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1959
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_resume_pci_link(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(pci_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((!((*(pci_priv)).plat_priv).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((*(pci_priv)).plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((*(pci_priv)).plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((*(pci_priv)).plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_resume_pci_link\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"%ps: prevent link resume\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
            return ((1 as i32)).wrapping_neg();
        }
        if (((((*(pci_priv)).pci_link_state) as i32)) == ((1 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_resume_pci_link\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"PCI link is already resumed\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        ret = cnss_set_pci_pwrctrl(pci_priv, ((1 as i32)) != 0);
        if (ret) != 0 {
            ret = ((11 as i32)).wrapping_neg();
            cnss_pci_update_link_event(pci_priv, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__lbl_out;
        }
        ret = cnss_set_pci_link(pci_priv, ((1 as i32)) != 0);
        if (ret) != 0 {
            ret = ((11 as i32)).wrapping_neg();
            cnss_pci_update_link_event(pci_priv, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            break '__lbl_out;
        }
        (*(pci_priv)).pci_link_state = (((1 as i32)) as u8);
        if (((((*((*(pci_priv)).pci_dev)).device) as i32)) != ((62 as i32))) {
            ret = pci_set_power_state((*(pci_priv)).pci_dev, (0 as i32));
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_resume_pci_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set D0, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
        }
        ret = cnss_set_pci_config_space(pci_priv, ((0 as i32)) != 0);
        if (ret) != 0 {
            break '__lbl_out;
        }
        ret = pci_enable_device((*(pci_priv)).pci_dev);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_resume_pci_link\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable PCI device, err = %d\n\0".as_ptr()) as *mut u8), ret);
            break '__lbl_out;
        }
        pci_set_master((*(pci_priv)).pci_dev);
        if ((*(pci_priv)).pci_link_down_ind) != 0 {
            (*(pci_priv)).pci_link_down_ind = (0 as u8);
        }
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 2030
unsafe extern "C" fn cnss_pci_update_link_event(mut pci_priv: *mut cnss_pci_data, mut r#type: u32, mut data: *mut core::ffi::c_void) {
    let mut bus_event: cnss_bus_event = core::mem::zeroed::<cnss_bus_event>();
    (bus_event).etype = r#type;
    (bus_event).event_data = data;
    cnss_pci_call_driver_uevent(pci_priv, (((6 as i32)) as u32), (((((&raw mut (bus_event))) as *mut cnss_bus_event)) as *mut core::ffi::c_void));
}

// source line 2042
#[inline(always)]
unsafe extern "C" fn cnss_mhi_report_error(mut pci_priv: *mut cnss_pci_data) {
    if !((*(pci_priv)).mhi_ctrl).is_null() {
        mhi_report_error((*(pci_priv)).mhi_ctrl);
    }
}

// source line 2057
#[inline(always)]
unsafe extern "C" fn cnss_fmd_mhi_report_error(mut pci_priv: *mut cnss_pci_data) {
}

// source line 2060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_notify_mhi_error(mut pci_priv: *mut cnss_pci_data) {
    if (!(!(pci_priv).is_null())) {
        return;
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_notify_mhi_error\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Notifying MHI about link down\n\0".as_ptr()) as *mut u8));
        cnss_mhi_report_error(pci_priv);
    }
}

// source line 2072
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_handle_linkdown(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut flags: u64 = (0 as u64);
    cnss_read_gpio_status_on_link_down(plat_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        panic(((b"cnss: PCI link is down\n\0".as_ptr()) as *const u8));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (pci_link_down_lock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_handle_linkdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link down recovery is in progress, ignore\n\0".as_ptr()) as *mut u8));
        spin_unlock_irqrestore((((&raw mut (pci_link_down_lock))) as *mut spinlock), flags);
        return;
    }
    (*(pci_priv)).pci_link_down_ind = (((1 as i32)) as u8);
    spin_unlock_irqrestore((((&raw mut (pci_link_down_lock))) as *mut spinlock), flags);
    if (((((*(pci_dev)).device) as i32)) == ((62 as i32))) {
        disable_irq_nosync((*(pci_dev)).irq);
    }
    cnss_pci_update_link_event(pci_priv, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_handle_linkdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: PCI link down, schedule recovery\n\0".as_ptr()) as *mut u8));
    reinit_completion((((&raw mut (*(pci_priv)).wake_event_complete)) as *mut completion));
    cnss_schedule_recovery((((&raw mut (*(pci_dev)).dev)) as *mut device), (((1 as i32)) as u32));
}

// source line 2108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_link_down(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_link_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link down recovery is already in progress\n\0".as_ptr()) as *mut u8));
        return ((16 as i32)).wrapping_neg();
    }
    if ((((((((*(pci_priv)).drv_connected_last) as i32)) != 0) && ((((of_property_read_bool(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"cnss-enable-self-recovery\0".as_ptr()) as *const u8))) as i32)) != 0))) && ((!((((*(plat_priv)).xdump_helper).wl_over_bt_enabled) != 0)))) {
        { let __lp = ((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64; let __old = *__lp; let __nv = (__old | ((1 as u64))); *__lp = __nv; __nv };
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI link down is detected by drivers, driver state 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    ret = cnss_pci_assert_perst(pci_priv);
    if (ret) != 0 {
        cnss_pci_handle_linkdown(pci_priv);
    }
    return ret;
}

// source line 2147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_reg_dump(mut dev: *mut device, mut buffer: *mut u8, mut len: u32) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_reg_dump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"No PCIe reg dump since PCIe is suspended(D3)\n\0".as_ptr()) as *mut u8));
        return ((13 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to get PCIe reg dump\n\0".as_ptr()) as *mut u8));
    return _cnss_pci_get_reg_dump(pci_priv, buffer, len);
}

// source line 2168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pcie_is_device_down(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_is_device_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_is_device_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    return (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) | ((((*(pci_priv)).pci_link_down_ind) as i32)));
}

// source line 2187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_is_device_down(mut dev: *mut device) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    return cnss_pcie_is_device_down(pci_priv);
}

// source line 2195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_shutdown_cleanup(mut pci_priv: *mut cnss_pci_data) -> i32 {
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_shutdown_cleanup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    clear_bit((((14 as i32)) as i64), (((((&raw mut ((*((*(pci_priv)).plat_priv)).ctrl_params).quirks)) as *mut u64)) as *mut u64));
    atomic_set((((&raw mut (*(pci_priv)).rddm_timeout_cnt)) as *mut atomic_t), (0 as i32));
    return __cnss_del_rddm_timer(pci_priv, ((b"cnss_pci_shutdown_cleanup\0".as_ptr()) as *const u8), (2205 as i32));
}

// source line 2208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_lock_reg_window(mut dev: *mut device, mut flags: *mut u64) {
    spin_lock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
}

// source line 2214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_unlock_reg_window(mut dev: *mut device, mut flags: *mut u64) {
    spin_unlock_bh((((&raw mut (pci_reg_window_lock))) as *mut spinlock));
}

// source line 2220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_pci_slot(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pci_slot\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_pci_slot\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    return (((*(plat_priv)).rc_num) as i32);
}

// source line 2252
unsafe extern "C" fn cnss_dump_line_buf(mut line_buf: *mut u8, mut data_len: u32, mut dumpall: bool) -> u32 {
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut res: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = ((b"\n\0".as_ptr()) as *const u8);
    let mut cur: u32 = (0 as u32);
    (*(line_buf).wrapping_offset((data_len) as isize)) = (0 as u8);
    ptr = line_buf;
    '__kf_loop_1: while (({ let __v: *mut u8 = strsep((((&raw mut (ptr))) as *mut *mut u8), delim); res = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if !(ptr).is_null() {
            if (strlen(((res) as *const u8))) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dump_line_buf\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s\n\0".as_ptr()) as *mut u8), res);
            }
            continue '__kf_loop_1;
        }
        cur = ((strlen(((res) as *const u8))) as u32);
        if (cur) != 0 {
            if (((((dumpall) as i32)) != 0) || (((((((((res) as usize as isize).wrapping_sub((line_buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) < ((((4 as i32)) as i64))))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dump_line_buf\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s\n\0".as_ptr()) as *mut u8), res);
                cur = (0 as u32);
            } else {
                memmove(((line_buf) as *mut core::ffi::c_void), ((res) as *const core::ffi::c_void), ((cur) as u64));
            }
        }
        break '__kf_loop_1;
    }
    memset((((line_buf).wrapping_offset((cur) as isize)) as *mut core::ffi::c_void), (0 as i32), ((((data_len).wrapping_sub(cur))) as u64));
    return cur;
}

// source line 2310
unsafe extern "C" fn cnss_pci_dump_sbl_log(mut pci_priv: *mut cnss_pci_data, mut start_addr: u32, mut size: u32) -> i32 {
    let mut line_buf: [u8; 81] = { let mut __init: [u8; 81] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut offset: u32 = 0 as u32;
    let mut val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = 0 as u32;
    let mut consecutive_zeros: u32 = (0 as u32);
    let mut cur: u32 = (0 as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sbl_log\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dumping SBL log data(@0x%x[%u]) start\n\0".as_ptr()) as *mut u8), start_addr, size);
    count = (({ let __a: u64 = ((size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            offset = ((((((start_addr) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
            val = (((((((((&raw mut (line_buf))) as *mut u8)).wrapping_offset((cur) as isize))) as *mut u8)) as *mut u32);
            ret = cnss_pci_reg_read(pci_priv, offset, val);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sbl_log\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read reg 0x%x, ret: %d\n\0".as_ptr()) as *mut u8), offset, ret);
                break '__kf_loop_1;
            }
            if (!(((*(val))) != 0)) {
                if (({ let __old = consecutive_zeros; let __nv = (__old).wrapping_add(1); consecutive_zeros = __nv; __old }) >= ((((4 as i32)) as u32))) {
                    break '__kf_loop_1;
                }
                continue '__kf_loop_1;
            } else {
                consecutive_zeros = (0 as u32);
            }
            { let __old = cur; let __nv = __old.wrapping_add((((4u64)) as u32)); cur = __nv; __nv };
            if ((cur) > ((((76 as i32)) as u32))) {
                cur = cnss_dump_line_buf((((&raw mut (line_buf))) as *mut u8), cur, ((0 as i32)) != 0);
            }
        }
    }
    if (cur) != 0 {
        cnss_dump_line_buf((((&raw mut (line_buf))) as *mut u8), cur, ((1 as i32)) != 0);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sbl_log\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dumping SBL log data(@0x%x[%u]) ret: %d\n\0".as_ptr()) as *mut u8), start_addr, size, ret);
    return ret;
}

// source line 2356
unsafe extern "C" fn cnss_pci_fetch_pbl_base_size(mut pci_priv: *mut cnss_pci_data, mut pbl_log_sram_start: *mut u32, mut pbl_log_max_size: *mut u32) -> i32 {
    let mut spare_reg2: u32 = 0 as u32;
    let mut magic: u32 = 0 as u32;
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    cnss_pci_reg_read(pci_priv, (((28312584 as i32)) as u32), (((&raw mut (spare_reg2))) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fetch_pbl_base_size\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"spare_reg2= %d\n\0".as_ptr()) as *mut u8), spare_reg2);
    cnss_pci_reg_read(pci_priv, spare_reg2, (((&raw mut (magic))) as *mut u32));
    if ((magic) != ((2864434397 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fetch_pbl_base_size\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Memory corrupted, invalid magic number: 0x%x\n\0".as_ptr()) as *mut u8), magic);
        return ((22 as i32)).wrapping_neg();
    }
    cnss_pci_reg_read(pci_priv, ((spare_reg2).wrapping_add((((8 as i32)) as u32))), pbl_log_sram_start);
    cnss_pci_reg_read(pci_priv, ((spare_reg2).wrapping_add((((4 as i32)) as u32))), pbl_log_max_size);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fetch_pbl_base_size\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"pbl_log_sram_start= %d\n\0".as_ptr()) as *mut u8), (*(pbl_log_sram_start)));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fetch_pbl_base_size\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"pbl_log_max_size= %d\n\0".as_ptr()) as *mut u8), (*(pbl_log_max_size)));
    return (0 as i32);
}

// source line 2390
unsafe extern "C" fn cnss_pci_dump_bl_sram_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut ee: u32 = 0 as u32;
    let mut mem_addr: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut pbl_log_max_size: u32 = 0 as u32;
    let mut sbl_log_max_size: u32 = 0 as u32;
    let mut pbl_log_sram_start: u32 = 0 as u32;
    let mut pbl_stage: u32 = 0 as u32;
    let mut sbl_log_start: u32 = 0 as u32;
    let mut sbl_log_size: u32 = 0 as u32;
    let mut pbl_wlan_boot_cfg: u32 = 0 as u32;
    let mut pbl_bootstrap_status: u32 = 0 as u32;
    let mut spare_reg3: u32 = 0 as u32;
    let mut spare_reg2: u32 = 0 as u32;
    let mut pbl_bootstrap_status_reg: u32 = (((26279944 as i32)) as u32);
    let mut sbl_log_def_start: u32 = (((20971520 as i32)) as u32);
    let mut sbl_log_def_end: u32 = (((25165824 as i32)) as u32);
    let mut i: i32 = 0 as i32;
    cnss_pci_soc_reset_cause_reg_dump(pci_priv);
    match (((*(pci_priv)).device_id) as i128) {
        4353 => '__kf_sw_1: {
            pbl_log_sram_start = (((20987224 as i32)) as u32);
            pbl_log_max_size = (((80 as i32)) as u32);
            sbl_log_max_size = (((44 as i32)) as u32);
            break '__kf_sw_1;
        },
        4355 => '__kf_sw_1: {
            pbl_log_sram_start = (((20987296 as i32)) as u32);
            pbl_log_max_size = (((40 as i32)) as u32);
            sbl_log_max_size = (((48 as i32)) as u32);
            break '__kf_sw_1;
        },
        4359 => '__kf_sw_1: {
            pbl_bootstrap_status_reg = (((27328520 as i32)) as u32);
            pbl_log_sram_start = (((20987288 as i32)) as u32);
            pbl_log_max_size = (((40 as i32)) as u32);
            sbl_log_max_size = (((48 as i32)) as u32);
            break '__kf_sw_1;
        },
        4362 => '__kf_sw_1: {
            pbl_bootstrap_status_reg = (((27328520 as i32)) as u32);
            pbl_log_sram_start = (((20987288 as i32)) as u32);
            pbl_log_max_size = (((40 as i32)) as u32);
            sbl_log_max_size = (((48 as i32)) as u32);
            break '__kf_sw_1;
        },
        4366 => '__kf_sw_1: {
            pbl_bootstrap_status_reg = (((27328520 as i32)) as u32);
            pbl_log_sram_start = (((20985408 as i32)) as u32);
            pbl_log_max_size = (((40 as i32)) as u32);
            sbl_log_max_size = (((4096 as i32)) as u32);
            sbl_log_def_end = (((25591808 as i32)) as u32);
            break '__kf_sw_1;
        },
        4370 => '__kf_sw_1: {
            pbl_bootstrap_status_reg = (((27807752 as i32)) as u32);
            pbl_log_sram_start = (((21019224 as i32)) as u32);
            pbl_log_max_size = (((40 as i32)) as u32);
            sbl_log_max_size = (((4096 as i32)) as u32);
            sbl_log_def_end = (((26214400 as i32)) as u32);
            break '__kf_sw_1;
        },
        4369 => '__kf_sw_1: {
            if (cnss_pci_fetch_pbl_base_size(pci_priv, (((&raw mut (pbl_log_sram_start))) as *mut u32), (((&raw mut (pbl_log_max_size))) as *mut u32))) != 0 {
                return;
            }
            pbl_bootstrap_status_reg = (((27328520 as i32)) as u32);
            sbl_log_max_size = (((4096 as i32)) as u32);
            sbl_log_def_end = (((25856000 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_pci_reg_read(pci_priv, (((28311800 as i32)) as u32), (((&raw mut (pbl_stage))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31515192 as i32)) as u32), (((&raw mut (sbl_log_start))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31515196 as i32)) as u32), (((&raw mut (sbl_log_size))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31599412 as i32)) as u32), (((&raw mut (pbl_wlan_boot_cfg))) as *mut u32));
    cnss_pci_reg_read(pci_priv, pbl_bootstrap_status_reg, (((&raw mut (pbl_bootstrap_status))) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCSR_PBL_LOGGING: 0x%08x PCIE_BHI_ERRDBG: Start: 0x%08x Size:0x%08x\n\0".as_ptr()) as *mut u8), pbl_stage, sbl_log_start, sbl_log_size);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PBL_WLAN_BOOT_CFG: 0x%08x PBL_BOOTSTRAP_STATUS: 0x%08x\n\0".as_ptr()) as *mut u8), pbl_wlan_boot_cfg, pbl_bootstrap_status);
    if (((*(pci_priv)).device_id) == ((((4369 as i32)) as u32))) {
        cnss_pci_reg_read(pci_priv, (((28312584 as i32)) as u32), (((&raw mut (spare_reg2))) as *mut u32));
        cnss_pci_reg_read(pci_priv, (((28312588 as i32)) as u32), (((&raw mut (spare_reg3))) as *mut u32));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCSR_SPARE_REG2: 0x%08x TCSR_SPARE_REG3: 0x%08x\n\0".as_ptr()) as *mut u8), spare_reg2, spare_reg3);
    }
    ee = mhi_get_exec_env((*(pci_priv)).mhi_ctrl);
    if ((((((ee) == ((((2 as i32)) as u32)))) || (((ee) == ((((4 as i32)) as u32)))))) || (((ee) == ((((7 as i32)) as u32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Avoid Dumping PBL log data in Mission mode\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dumping PBL log data\n\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4u64)) as i32)); i = __nv; __nv }; }
            if !(((((i) as u32)) < (pbl_log_max_size))) { break '__kf_loop_2; }
            mem_addr = ((pbl_log_sram_start).wrapping_add(((i) as u32)));
            if (cnss_pci_reg_read(pci_priv, mem_addr, (((&raw mut (val))) as *mut u32))) != 0 {
                break '__kf_loop_2;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"SRAM[0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), mem_addr, val);
        }
    }
    sbl_log_size = (if ((sbl_log_size) > (sbl_log_max_size)) { sbl_log_max_size } else { sbl_log_size });
    if ((((((sbl_log_start) < (sbl_log_def_start))) || (((sbl_log_start) > (sbl_log_def_end))))) || (((((sbl_log_start).wrapping_add(sbl_log_size))) > (sbl_log_def_end)))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid SBL log data\n\0".as_ptr()) as *mut u8));
        return;
    }
    ee = mhi_get_exec_env((*(pci_priv)).mhi_ctrl);
    if ((((((ee) == ((((2 as i32)) as u32)))) || (((ee) == ((((4 as i32)) as u32)))))) || (((ee) == ((((7 as i32)) as u32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_bl_sram_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Avoid Dumping SBL log data in Mission mode\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_pci_dump_sbl_log(pci_priv, sbl_log_start, sbl_log_size);
}

// source line 2512
unsafe extern "C" fn cnss_pci_dump_sram(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut i: u32 = 0 as u32;
    let mut mem_addr: u32 = 0 as u32;
    let mut dump_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    plat_priv = (*(pci_priv)).plat_priv;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sram\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"SRAM dump: start addr 0x%x, size 0x%x\n\0".as_ptr()) as *mut u8), (*(plat_priv)).sram_dump_start_addr, (*(plat_priv)).sram_dump_size);
    if (!(((*(plat_priv)).sram_dump_size) != 0)) {
        return;
    }
    if !((*(plat_priv)).sram_dump).is_null() {
        memset((((*(plat_priv)).sram_dump) as *mut core::ffi::c_void), (0 as i32), (((*(plat_priv)).sram_dump_size) as u64));
    } else {
        (*(plat_priv)).sram_dump = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((*(plat_priv)).sram_dump_size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((*(plat_priv)).sram_dump_size) as u64));
}
_res } }) as *mut u8);
    }
    if (!(!((*(plat_priv)).sram_dump).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sram\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"SRAM dump memory is not allocated\n\0".as_ptr()) as *mut u8));
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sram\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dumping SRAM at 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).sram_dump);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((4u64)) as u32)); i = __nv; __nv }; }
            if !(((i) < ((*(plat_priv)).sram_dump_size))) { break '__kf_loop_1; }
            mem_addr = (((*(plat_priv)).sram_dump_start_addr).wrapping_add(i));
            dump_ptr = ((((*(plat_priv)).sram_dump).wrapping_offset((i) as isize)) as *mut u32);
            ret = cnss_pci_reg_read(pci_priv, mem_addr, dump_ptr);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_sram\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"SRAM Dump failed at 0x%x, %d\n\0".as_ptr()) as *mut u8), mem_addr, ret);
                break '__kf_loop_1;
            }
            if (!(({ let __a: u32 = i; let __b: u32 = (((262144 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                { __might_resched(((b"cnss2/pci.c\0".as_ptr()) as *const u8), (2551 as i32), (0 as u32));
_cond_resched() };
            }
        }
    }
}

// source line 2556
unsafe extern "C" fn cnss_pci_handle_mhi_poweron_timeout(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut ret: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_handle_mhi_poweron_timeout\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: MHI power up returns timeout\n\0".as_ptr()) as *mut u8));
    ret = cnss_pci_check_link_status(pci_priv);
    if (ret) != 0 {
        return ret;
    }
    if (((((cnss_mhi_scan_rddm_cookie(pci_priv, (3405695694 as u32))) as i32)) != 0) || (((cnss_get_dev_sol_value(plat_priv)) > ((0 as i32))))) {
        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!(((*(pci_priv)).pci_link_down_ind) != 0)))) {
            __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_handle_mhi_poweron_timeout\0".as_ptr()) as *const u8), (2575 as i32));
        }
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_handle_mhi_poweron_timeout\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"RDDM cookie is not set and device SOL is low\n\0".as_ptr()) as *mut u8));
        cnss_mhi_debug_reg_dump(pci_priv);
        cnss_pci_bhi_debug_reg_dump(pci_priv);
        cnss_pci_soc_scratch_reg_dump(pci_priv);
        cnss_pci_dump_bl_sram_mem(pci_priv);
        cnss_pci_dump_sram(pci_priv);
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2590
unsafe extern "C" fn cnss_mhi_state_to_str(mut mhi_state: u32) -> *mut u8 {
    match ((mhi_state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"INIT\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"DEINIT\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"POWER_ON\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"POWERING_OFF\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"POWER_OFF\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"FORCE_POWER_OFF\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"SUSPEND\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"RESUME\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"TRIGGER_RDDM\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"RDDM_DONE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 2618
unsafe extern "C" fn cnss_pci_check_mhi_state_bit(mut pci_priv: *mut cnss_pci_data, mut mhi_state: u32) -> i32 {
    match ((mhi_state) as i128) {
        0 => '__kf_sw_1: {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        4 | 6 => '__kf_sw_1: {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                return (0 as i32);
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_mhi_state_bit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unhandled MHI state: %s(%d)\n\0".as_ptr()) as *mut u8), cnss_mhi_state_to_str(mhi_state), mhi_state);
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_mhi_state_bit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Cannot set MHI state %s(%d) in current MHI state (0x%lx)\n\0".as_ptr()) as *mut u8), cnss_mhi_state_to_str(mhi_state), mhi_state, (*(pci_priv)).mhi_state);
    if ((mhi_state) != ((((8 as i32)) as u32))) {
        {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_check_mhi_state_bit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (2662 as i32));
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 2667
unsafe extern "C" fn cnss_pci_is_rddm_state(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    if (((!(!(plat_priv).is_null()))) || ((!(!((*(plat_priv)).bus_priv).is_null())))) {
        return (0 as i32);
    }
    if (((*(plat_priv)).bus_type) != ((0 as i32))) {
        return (0 as i32);
    }
    pci_priv = (((*(plat_priv)).bus_priv) as *mut cnss_pci_data);
    if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
        return (0 as i32);
    }
    return (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) });
}

// source line 2684
unsafe extern "C" fn cnss_rddm_trigger_debug(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut read_val: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((!(!(pci_priv).is_null()))) || ((((*(pci_priv)).device_id) != ((((4355 as i32)) as u32))))) {
        return ((95 as i32)).wrapping_neg();
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_debug\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Write GCC Spare with ACE55 Pattern\0".as_ptr()) as *mut u8));
    cnss_pci_reg_write(pci_priv, (((31720208 as i32)) as u32), (((708181 as i32)) as u32));
    ret = cnss_pci_reg_read(pci_priv, (((31720208 as i32)) as u32), (((((&raw mut (read_val))) as *mut i32)) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_debug\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Read back GCC Spare: 0x%x, ret: %d\0".as_ptr()) as *mut u8), read_val, ret);
    ret = cnss_pci_reg_read(pci_priv, (((31720048 as i32)) as u32), (((((&raw mut (read_val))) as *mut i32)) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_debug\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Warm reset allowed check: 0x%x, ret: %d\0".as_ptr()) as *mut u8), read_val, ret);
    return ret;
}

// source line 2704
unsafe extern "C" fn cnss_rddm_trigger_check(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut read_val: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut pbl_stage: u32 = 0 as u32;
    let mut sbl_log_start: u32 = 0 as u32;
    let mut sbl_log_size: u32 = 0 as u32;
    let mut pbl_wlan_boot_cfg: u32 = 0 as u32;
    if (((!(!(pci_priv).is_null()))) || ((((*(pci_priv)).device_id) != ((((4355 as i32)) as u32))))) {
        return ((95 as i32)).wrapping_neg();
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = cnss_pci_reg_read(pci_priv, (((31720208 as i32)) as u32), (((((&raw mut (read_val))) as *mut i32)) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_check\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Read GCC spare to check reset status: 0x%x, ret: %d\0".as_ptr()) as *mut u8), read_val, ret);
    cnss_pci_reg_read(pci_priv, (((28311800 as i32)) as u32), (((&raw mut (pbl_stage))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31515192 as i32)) as u32), (((&raw mut (sbl_log_start))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31515196 as i32)) as u32), (((&raw mut (sbl_log_size))) as *mut u32));
    cnss_pci_reg_read(pci_priv, (((31599412 as i32)) as u32), (((&raw mut (pbl_wlan_boot_cfg))) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_check\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TCSR_PBL_LOGGING: 0x%08x PCIE_BHI_ERRDBG: Start: 0x%08x Size:0x%08x \n\0".as_ptr()) as *mut u8), pbl_stage, sbl_log_start, sbl_log_size);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_rddm_trigger_check\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PBL_WLAN_BOOT_CFG: 0x%08x\n\0".as_ptr()) as *mut u8), pbl_wlan_boot_cfg);
    return ret;
}

// source line 2730
unsafe extern "C" fn cnss_pci_set_mhi_state_bit(mut pci_priv: *mut cnss_pci_data, mut mhi_state: u32) {
    match ((mhi_state) as i128) {
        0 => '__kf_sw_1: {
            set_bit((0 as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            clear_bit((0 as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            set_bit((((2 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            clear_bit((((2 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            clear_bit((((3 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            clear_bit((((8 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            clear_bit((((9 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            clear_bit((((10 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            clear_bit((((6 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            set_bit((((8 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            set_bit((((10 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state_bit\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unhandled MHI state (%d)\n\0".as_ptr()) as *mut u8), mhi_state);
        },
    }
}

// source line 2772
unsafe extern "C" fn cnss_mhi_pm_force_resume(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return mhi_pm_resume_force((*(pci_priv)).mhi_ctrl);
}

// source line 2783
unsafe extern "C" fn cnss_pci_set_mhi_state(mut pci_priv: *mut cnss_pci_data, mut mhi_state: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                retry = (0 as i32);
                if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
                    return (0 as i32);
                }
                if ((mhi_state) < ((0 as u32))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid MHI state (%d)\n\0".as_ptr()) as *mut u8), mhi_state);
                    return ((22 as i32)).wrapping_neg();
                }
                ret = cnss_pci_check_mhi_state_bit(pci_priv, mhi_state);
                if (ret) != 0 {
                    __kforge_lbl = 13; continue '__kforge_sm;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Setting MHI state: %s(%d)\n\0".as_ptr()) as *mut u8), cnss_mhi_state_to_str(mhi_state), mhi_state);
                match ((mhi_state) as i128) {
                    0 => '__kf_sw_1: {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    },
                    1 => '__kf_sw_1: {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    },
                    2 => '__kf_sw_1: {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    },
                    4 => '__kf_sw_1: {
                        __kforge_lbl = 4; continue '__kforge_sm;
                    },
                    5 => '__kf_sw_1: {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    },
                    6 => '__kf_sw_1: {
                        __kforge_lbl = 6; continue '__kforge_sm;
                    },
                    7 => '__kf_sw_1: {
                        __kforge_lbl = 8; continue '__kforge_sm;
                    },
                    8 => '__kf_sw_1: {
                        __kforge_lbl = 9; continue '__kforge_sm;
                    },
                    10 => '__kf_sw_1: {
                        __kforge_lbl = 10; continue '__kforge_sm;
                    },
                    _ => '__kf_sw_1: {
                        __kforge_lbl = 11; continue '__kforge_sm;
                    },
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_0
            1 => {
                ret = mhi_prepare_for_power_up((*(pci_priv)).mhi_ctrl);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_1
            2 => {
                mhi_unprepare_after_power_down((*(pci_priv)).mhi_ctrl);
                ret = (0 as i32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_2
            3 => {
                ret = mhi_sync_power_up((*(pci_priv)).mhi_ctrl);
                if (((!((ret) != 0))) && ((!((*((*(pci_priv)).mhi_ctrl)).img_pre_alloc)))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Notify MHI to use already allocated images\n\0".as_ptr()) as *mut u8));
                    (*((*(pci_priv)).mhi_ctrl)).img_pre_alloc = ((1 as i32)) != 0;
                }
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_3
            4 => {
                mhi_power_down((*(pci_priv)).mhi_ctrl, ((1 as i32)) != 0);
                ret = (0 as i32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_4
            5 => {
                mhi_power_down((*(pci_priv)).mhi_ctrl, ((0 as i32)) != 0);
                ret = (0 as i32);
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_5
            6 => {
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: retry_mhi_suspend
            7 => {
                mutex_lock((((&raw mut (*((*(pci_priv)).mhi_ctrl)).pm_mutex)) as *mut mutex));
                if ((*(pci_priv)).drv_connected_last) != 0 {
                    ret = cnss_mhi_pm_fast_suspend(pci_priv, ((1 as i32)) != 0);
                } else {
                    ret = mhi_pm_suspend((*(pci_priv)).mhi_ctrl);
                }
                mutex_unlock((((&raw mut (*((*(pci_priv)).mhi_ctrl)).pm_mutex)) as *mut mutex));
                if ((((ret) == (((16 as i32)).wrapping_neg()))) && ((({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((3 as i32))))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry MHI suspend #%d\n\0".as_ptr()) as *mut u8), retry);
                    usleep_range((((5000 as i32)) as u64), (((6000 as i32)) as u64));
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_6
            8 => {
                mutex_lock((((&raw mut (*((*(pci_priv)).mhi_ctrl)).pm_mutex)) as *mut mutex));
                if ((*(pci_priv)).drv_connected_last) != 0 {
                    ret = __cnss_pci_prevent_l1((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
                    if (ret) != 0 {
                        mutex_unlock((((&raw mut (*((*(pci_priv)).mhi_ctrl)).pm_mutex)) as *mut mutex));
                        __kforge_lbl = 12; continue '__kforge_sm;
                    }
                    ret = cnss_mhi_pm_fast_resume(pci_priv, ((1 as i32)) != 0);
                    __cnss_pci_allow_l1((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
                } else {
                    if (((*(pci_priv)).device_id) == ((((4353 as i32)) as u32))) {
                        ret = cnss_mhi_pm_force_resume(pci_priv);
                    } else {
                        ret = mhi_pm_resume((*(pci_priv)).mhi_ctrl);
                    }
                }
                mutex_unlock((((&raw mut (*((*(pci_priv)).mhi_ctrl)).pm_mutex)) as *mut mutex));
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_7
            9 => {
                cnss_rddm_trigger_debug(pci_priv);
                ret = mhi_force_rddm_mode((*(pci_priv)).mhi_ctrl);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to trigger RDDM, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    cnss_rddm_trigger_check(pci_priv);
                }
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_8
            10 => {
                __kforge_lbl = 12; continue '__kforge_sm;
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: __kf_swc_0_9
            11 => {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unhandled MHI state (%d)\n\0".as_ptr()) as *mut u8), mhi_state);
                ret = ((22 as i32)).wrapping_neg();
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_swend_0
            12 => {
                if (ret) != 0 {
                    __kforge_lbl = 13; continue '__kforge_sm;
                }
                cnss_pci_set_mhi_state_bit(pci_priv, mhi_state);
                return (0 as i32);
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: out
            13 => {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_mhi_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set MHI state: %s(%d), err = %d\n\0".as_ptr()) as *mut u8), cnss_mhi_state_to_str(mhi_state), mhi_state, ret);
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2890
unsafe extern "C" fn cnss_pci_config_msi_addr(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!((pci_dev::__bf_get_msix_enabled(((pci_dev) as *const pci_dev))) != 0)) {
        return ret;
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_config_msi_addr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), ((b"msix-match-addr\0".as_ptr()) as *const u8), (((&raw mut (*(pci_priv)).msix_addr)) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_config_msi_addr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MSI-X Match address is 0x%X\n\0".as_ptr()) as *mut u8), (*(pci_priv)).msix_addr);
    return ret;
}

// source line 2917
unsafe extern "C" fn cnss_pci_config_msi_data(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut msi_desc: *mut msi_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msi_desc);
    let mut msi_config: *mut cnss_msi_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_msi_config);
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    msi_config = (*(pci_priv)).msi_config;
    if (pci_dev::__bf_get_msix_enabled(((pci_dev) as *const pci_dev))) != 0 {
        (*(pci_priv)).msi_ep_base_data = ((*((*(msi_config)).users).wrapping_offset(((0 as i32)) as isize))).base_vector;
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_config_msi_data\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MSI-X base data is %d\n\0".as_ptr()) as *mut u8), (*(pci_priv)).msi_ep_base_data);
        return (0 as i32);
    }
    msi_desc = irq_get_msi_desc((*(pci_dev)).irq);
    if (!(!(msi_desc).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_config_msi_data\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"msi_desc is NULL!\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(pci_priv)).msi_ep_base_data = ((*(msi_desc)).msg).data;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_config_msi_data\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MSI base data is %d\n\0".as_ptr()) as *mut u8), (*(pci_priv)).msi_ep_base_data);
    return (0 as i32);
}

// source line 3133
unsafe extern "C" fn cnss_get_plat_priv_when_register_driver(mut driver_ops: *mut cnss_wlan_driver) -> *mut cnss_plat_data {
    return cnss_bus_dev_to_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
}

// source line 3139
unsafe extern "C" fn cnss_get_plat_priv_when_unregister_driver(mut driver_ops: *mut cnss_wlan_driver) -> *mut cnss_plat_data {
    return cnss_bus_dev_to_plat_priv((core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
}

// source line 3144
unsafe extern "C" fn cnss_pci_store_qrtr_node_id(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return (0 as i32);
}

// source line 3211
unsafe extern "C" fn cnss_pci_get_one_msi_assignment(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return (0 as i32);
}

// source line 3216
unsafe extern "C" fn cnss_pci_fallback_one_msi(mut pci_priv: *mut cnss_pci_data, mut num_vectors: *mut i32) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3222
unsafe extern "C" fn cnss_pci_is_one_msi(mut pci_priv: *mut cnss_pci_data) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3227
unsafe extern "C" fn cnss_pci_is_force_one_msi(mut pci_priv: *mut cnss_pci_data) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_start_mhi(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut timeout: u32 = 0 as u32;
    let mut retry: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                timeout = (0 as u32);
                retry = (0 as i32);
                if (!(!(pci_priv).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_start_mhi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
                    return ((19 as i32)).wrapping_neg();
                }
                plat_priv = (*(pci_priv)).plat_priv;
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    return (0 as i32);
                }
                if (((*(plat_priv)).ctrl_params).mhi_timeout) != 0 {
                    (*((*(pci_priv)).mhi_ctrl)).timeout_ms = ((*(plat_priv)).ctrl_params).mhi_timeout;
                }
                cnss_mhi_set_m2_timeout_ms(pci_priv, ((*(plat_priv)).ctrl_params).mhi_m2_timeout);
                ret = cnss_pci_set_mhi_state(pci_priv, (0 as u32));
                if (ret) != 0 {
                    return ret;
                }
                timeout = (*((*(pci_priv)).mhi_ctrl)).timeout_ms;
                { let __lp = ((&raw mut (*((*(pci_priv)).mhi_ctrl)).timeout_ms)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((6 as i32)) as u32)); *__lp = __nv; __nv };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = cnss_pci_store_qrtr_node_id(pci_priv);
                if (ret) != 0 {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((3 as i32))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        return ret;
                    }
                }
                mod_timer((((&raw mut (*(pci_priv)).boot_debug_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((7000 as i32)) as u32)))));
                ret = cnss_pci_set_mhi_state(pci_priv, (((2 as i32)) as u32));
                cnss_timer_delete_sync((((&raw mut (*(pci_priv)).boot_debug_timer)) as *mut timer_list));
                if ((ret) == ((0 as i32))) {
                    cnss_wlan_adsp_pc_enable(pci_priv, ((0 as i32)) != 0);
                }
                (*((*(pci_priv)).mhi_ctrl)).timeout_ms = timeout;
                if ((ret) == (((110 as i32)).wrapping_neg())) {
                    set_bit((((2 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64));
                    ret = cnss_pci_handle_mhi_poweron_timeout(pci_priv);
                } else {
                    if (!((ret) != 0)) {
                        if cnss_pci_is_one_msi(pci_priv) {
                            ret = cnss_pci_config_msi_data(pci_priv);
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3311
unsafe extern "C" fn cnss_pci_power_off_mhi(mut pci_priv: *mut cnss_pci_data, mut mhi_force_power_off: bool) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_power_off_mhi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MHI is already powered off\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_wlan_adsp_pc_enable(pci_priv, ((1 as i32)) != 0);
    cnss_pci_set_mhi_state_bit(pci_priv, (((7 as i32)) as u32));
    cnss_pci_set_mhi_state_bit(pci_priv, (((3 as i32)) as u32));
    if (((!(((*(pci_priv)).pci_link_down_ind) != 0))) && ((!(mhi_force_power_off)))) {
        cnss_pci_set_mhi_state(pci_priv, (((4 as i32)) as u32));
    } else {
        cnss_pci_set_mhi_state(pci_priv, (((5 as i32)) as u32));
    }
}

// source line 3332
unsafe extern "C" fn cnss_pci_deinit_mhi(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_deinit_mhi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MHI is already deinited\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_pci_set_mhi_state(pci_priv, (((1 as i32)) as u32));
}

// source line 3347
unsafe extern "C" fn cnss_pci_get_wlaon_pwr_ctrl_info(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut dev: *mut device = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
    (*(plat_priv)).set_wlaon_pwr_ctrl = ((of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"qcom,set-wlaon-pwr-ctrl\0".as_ptr()) as *const u8))) as u8);
    if (((!(((*(plat_priv)).set_wlaon_pwr_ctrl) != 0))) && (!((*(plat_priv)).dev_node).is_null())) {
        (*(plat_priv)).set_wlaon_pwr_ctrl = ((of_property_read_bool((((*(plat_priv)).dev_node) as *const device_node), ((b"qcom,set-wlaon-pwr-ctrl\0".as_ptr()) as *const u8))) as u8);
    }
    if ((((((*(plat_priv)).set_wlaon_pwr_ctrl) as i32)) != 0) && (!((*(plat_priv)).dev_node).is_null())) {
        (*(plat_priv)).wlaon_pwr_ctrl_otp_supported = ((of_property_read_bool((((*(plat_priv)).dev_node) as *const device_node), ((b"qcom,wlaon-pwr-ctrl-otp-supported\0".as_ptr()) as *const u8))) as u8);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_wlaon_pwr_ctrl_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"set_wlaon_pwr_ctrl is %d, otp in cmn aon is %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).set_wlaon_pwr_ctrl) as i32), (((*(plat_priv)).wlaon_pwr_ctrl_otp_supported) as i32));
}

// source line 3377
unsafe extern "C" fn cnss_pci_set_wlaon_pwr_ctrl(mut pci_priv: *mut cnss_pci_data, mut set_vddd4blow: bool, mut set_shutdown: bool, mut do_force_wake: bool) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut pwr_ctrl_value: u32 = 0 as u32;
    '__lbl_force_wake_put: {
        plat_priv = (*(pci_priv)).plat_priv;
        if (!(((*(plat_priv)).set_wlaon_pwr_ctrl) != 0)) {
            return;
        }
        if (((((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32)))) || (((((*(pci_priv)).pci_link_down_ind) as i32)) != 0)) {
            return;
        }
        if do_force_wake {
            if (cnss_pci_force_wake_get(pci_priv)) != 0 {
                return;
            }
        }
        ret = cnss_pci_reg_read(pci_priv, (((33030940 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_wlaon_pwr_ctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read register offset 0x%x, err = %d\n\0".as_ptr()) as *mut u8), (33030940 as i32), ret);
            break '__lbl_force_wake_put;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_wlaon_pwr_ctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Read register offset 0x%x, val = 0x%x\n\0".as_ptr()) as *mut u8), (33030940 as i32), val);
        pwr_ctrl_value = (((4 as i32)) as u32);
        if ((*(plat_priv)).wlaon_pwr_ctrl_otp_supported) != 0 {
            { let __old = pwr_ctrl_value; let __nv = (__old | ((((8 as i32)) as u32))); pwr_ctrl_value = __nv; __nv };
        }
        if set_vddd4blow {
            { let __old = val; let __nv = (__old | (pwr_ctrl_value)); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old & ((!(pwr_ctrl_value)))); val = __nv; __nv };
        }
        if set_shutdown {
            { let __old = val; let __nv = (__old | ((((1 as i32)) as u32))); val = __nv; __nv };
        } else {
            { let __old = val; let __nv = (__old & ((((!((1 as i32)))) as u32))); val = __nv; __nv };
        }
        ret = cnss_pci_reg_write(pci_priv, (((33030940 as i32)) as u32), val);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_wlaon_pwr_ctrl\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to write register offset 0x%x, err = %d\n\0".as_ptr()) as *mut u8), (33030940 as i32), ret);
            break '__lbl_force_wake_put;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_wlaon_pwr_ctrl\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Write val 0x%x to register offset 0x%x\n\0".as_ptr()) as *mut u8), val, (33030940 as i32));
        if set_shutdown {
            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        }
    } // label: force_wake_put
    if do_force_wake {
        cnss_pci_force_wake_put(pci_priv);
    }
}

// source line 3439
unsafe extern "C" fn cnss_pci_get_device_timestamp(mut pci_priv: *mut cnss_pci_data, mut time_us: *mut u64) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut low: u32 = 0 as u32;
    let mut high: u32 = 0 as u32;
    let mut device_ticks: u64 = 0 as u64;
    if (!(((*(plat_priv)).device_freq_hz) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_device_timestamp\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Device time clock frequency is not valid\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            cnss_pci_reg_read(pci_priv, (((2600 as i32)) as u32), (((&raw mut (low))) as *mut u32));
            cnss_pci_reg_read(pci_priv, (((2604 as i32)) as u32), (((&raw mut (high))) as *mut u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_pci_reg_read(pci_priv, (((33030424 as i32)) as u32), (((&raw mut (low))) as *mut u32));
            cnss_pci_reg_read(pci_priv, (((33030428 as i32)) as u32), (((&raw mut (high))) as *mut u32));
            break '__kf_sw_1;
        },
    }
    device_ticks = ((((((high) as u64)) << (((32 as i32)) as u32))) | (((low) as u64)));
    { let mut __base: u32 = { let __a: u32 = (*(plat_priv)).device_freq_hz; let __b: u32 = (((100000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __rem: u32 = (({ let __a: u64 = device_ticks; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
device_ticks = { let __a: u64 = device_ticks; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    (*(time_us)) = ((device_ticks).wrapping_mul((((10 as i32)) as u64)));
    return (0 as i32);
}

// source line 3473
unsafe extern "C" fn cnss_pci_enable_time_sync_counter(mut pci_priv: *mut cnss_pci_data) {
    match (((*(pci_priv)).device_id) as i128) {
        4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            return;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    cnss_pci_reg_write(pci_priv, (((33030432 as i32)) as u32), (2147483648 as u32));
}

// source line 3490
unsafe extern "C" fn cnss_pci_clear_time_sync_counter(mut pci_priv: *mut cnss_pci_data) {
    match (((*(pci_priv)).device_id) as i128) {
        4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            return;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    cnss_pci_reg_write(pci_priv, (((33030432 as i32)) as u32), (0 as u32));
}

// source line 3508
unsafe extern "C" fn cnss_pci_time_sync_reg_update(mut pci_priv: *mut cnss_pci_data, mut low: u32, mut high: u32) {
    let mut time_reg_low: u32 = 0 as u32;
    let mut time_reg_high: u32 = 0 as u32;
    match (((*(pci_priv)).device_id) as i128) {
        4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            time_reg_low = (((((2300 as i32)) as u32)).wrapping_add((((*((*(pci_priv)).plat_priv)).num_shadow_regs_v3).wrapping_mul((((4 as i32)) as u32)))));
            time_reg_high = ((time_reg_low).wrapping_add((((4 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            time_reg_low = (((2436 as i32)) as u32);
            time_reg_high = (((2440 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    cnss_pci_reg_write(pci_priv, time_reg_low, low);
    cnss_pci_reg_write(pci_priv, time_reg_high, high);
    cnss_pci_reg_read(pci_priv, time_reg_low, (((&raw mut (low))) as *mut u32));
    cnss_pci_reg_read(pci_priv, time_reg_high, (((&raw mut (high))) as *mut u32));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_time_sync_reg_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Updated time sync regs [0x%x] = 0x%x, [0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), time_reg_low, low, time_reg_high, high);
}

// source line 3542
unsafe extern "C" fn cnss_pci_update_timestamp(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut flags: u64 = 0 as u64;
    let mut host_time_us: u64 = 0 as u64;
    let mut device_time_us: u64 = 0 as u64;
    let mut offset: u64 = 0 as u64;
    let mut low: u32 = 0 as u32;
    let mut high: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_allow_l1: {
            '__lbl_force_wake_put: {
                plat_priv = (*(pci_priv)).plat_priv;
                dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
                flags = (0 as u64);
                ret = __cnss_pci_prevent_l1(dev);
                if (ret) != 0 {
                    break '__lbl_out;
                }
                ret = cnss_pci_force_wake_get(pci_priv);
                if (ret) != 0 {
                    break '__lbl_allow_l1;
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (time_sync_lock))) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                cnss_pci_clear_time_sync_counter(pci_priv);
                cnss_pci_enable_time_sync_counter(pci_priv);
                host_time_us = cnss_get_host_timestamp(plat_priv);
                ret = cnss_pci_get_device_timestamp(pci_priv, (((&raw mut (device_time_us))) as *mut u64));
                cnss_pci_clear_time_sync_counter(pci_priv);
                spin_unlock_irqrestore((((&raw mut (time_sync_lock))) as *mut spinlock), flags);
                if (ret) != 0 {
                    break '__lbl_force_wake_put;
                }
                if ((host_time_us) < (device_time_us)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_timestamp\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Host time (%llu us) is smaller than device time (%llu us), stop\n\0".as_ptr()) as *mut u8), host_time_us, device_time_us);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_force_wake_put;
                }
                offset = ((host_time_us).wrapping_sub(device_time_us));
                (*(plat_priv)).pcie_time_sync_offset = offset;
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_timestamp\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host time = %llu us, device time = %llu us, offset = %llu us\n\0".as_ptr()) as *mut u8), host_time_us, device_time_us, offset);
                low = ((((offset) & ((((4294967295 as u32)) as u64)))) as u32);
                high = ((((offset) >> (((32 as i32)) as u32))) as u32);
                cnss_pci_time_sync_reg_update(pci_priv, low, high);
            } // label: force_wake_put
            cnss_pci_force_wake_put(pci_priv);
        } // label: allow_l1
        __cnss_pci_allow_l1(dev);
    } // label: out
    return ret;
    0 as i32
}

// source line 3594
unsafe extern "C" fn cnss_pci_time_sync_work_hdlr(mut work: *mut work_struct) {
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut time_sync_period_ms: u32 = 0 as u32;
    '__lbl_runtime_pm_put: {
        pci_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((504 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pci_data) };
        plat_priv = (*(pci_priv)).plat_priv;
        time_sync_period_ms = ((*(plat_priv)).ctrl_params).time_sync_period;
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_time_sync_work_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Time sync is disabled\n\0".as_ptr()) as *mut u8));
            return;
        }
        if (!((time_sync_period_ms) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_time_sync_work_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip time sync as time period is 0\n\0".as_ptr()) as *mut u8));
            return;
        }
        if (cnss_pci_is_device_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device))) != 0 {
            return;
        }
        if ((cnss_pci_pm_runtime_get_sync(pci_priv, (0 as u32))) < ((0 as i32))) {
            break '__lbl_runtime_pm_put;
        }
        mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
        cnss_pci_update_timestamp(pci_priv);
        mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
        schedule_delayed_work((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work), msecs_to_jiffies(time_sync_period_ms));
    } // label: runtime_pm_put
    cnss_pci_pm_runtime_mark_last_busy(pci_priv);
    cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
}

// source line 3629
unsafe extern "C" fn cnss_pci_start_time_sync_update(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((95 as i32)).wrapping_neg();
        },
    }
    if (!(((*(plat_priv)).device_freq_hz) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_start_time_sync_update\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device time clock frequency is not valid, skip time sync\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_pci_time_sync_work_hdlr((((&raw mut ((*(pci_priv)).time_sync_work).work)) as *mut work_struct));
    return (0 as i32);
}

// source line 3656
unsafe extern "C" fn cnss_pci_stop_time_sync_update(mut pci_priv: *mut cnss_pci_data) {
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    cancel_delayed_work_sync((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work));
}

// source line 3674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_set_therm_cdev_state(mut pci_priv: *mut cnss_pci_data, mut thermal_state: u64, mut tcdev_id: i32) -> i32 {
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_therm_cdev_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL!\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    if (((!(!((*(pci_priv)).driver_ops).is_null()))) || ((!(((*((*(pci_priv)).driver_ops)).set_therm_cdev_state).is_some())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_therm_cdev_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"driver_ops or set_therm_cdev_state is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (((*((*(pci_priv)).driver_ops)).set_therm_cdev_state).unwrap_unchecked())((*(pci_priv)).pci_dev, thermal_state, tcdev_id);
}

// source line 3693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_update_time_sync_period(mut pci_priv: *mut cnss_pci_data, mut time_sync_period: u32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    cnss_pci_stop_time_sync_update(pci_priv);
    ((*(plat_priv)).ctrl_params).time_sync_period = time_sync_period;
    cnss_pci_start_time_sync_update(pci_priv);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_time_sync_period\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"WLAN time sync period %u ms\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).ctrl_params).time_sync_period);
    return (0 as i32);
}

// source line 3712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_call_driver_probe(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(!(pci_priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        plat_priv = (*(pci_priv)).plat_priv;
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Reboot is in progress, skip driver probe\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip driver probe\n\0".as_ptr()) as *mut u8));
            break '__lbl_out;
        }
        if (!(!((*(pci_priv)).driver_ops).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"driver_ops is NULL\n\0".as_ptr()) as *mut u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            ret = (((*((*(pci_priv)).driver_ops)).reinit).unwrap_unchecked())((*(pci_priv)).pci_dev, (*(pci_priv)).pci_device_id);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to reinit host driver, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            complete((((&raw mut (*(plat_priv)).recovery_complete)) as *mut completion));
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                ret = (((*((*(pci_priv)).driver_ops)).probe).unwrap_unchecked())((*(pci_priv)).pci_dev, (*(pci_priv)).pci_device_id);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to probe host driver, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
                    break '__lbl_out;
                }
                clear_bit((((4 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                set_bit((((8 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                cnss_pci_free_blob_mem(pci_priv);
                complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
            } else {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    ret = (((*((*(pci_priv)).driver_ops)).idle_restart).unwrap_unchecked())((*(pci_priv)).pci_dev, (*(pci_priv)).pci_device_id);
                    if (ret) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to idle restart host driver, err = %d\n\0".as_ptr()) as *mut u8), ret);
                        (*(plat_priv)).power_up_error = ret;
                        complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
                        break '__lbl_out;
                    }
                    clear_bit((((6 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    complete_all((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
                } else {
                    complete((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
                }
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            __pm_relax((*(plat_priv)).recovery_ws);
        }
        cnss_pci_start_time_sync_update(pci_priv);
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 3791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_call_driver_remove(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_remove\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip driver remove\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    }
    if (!(!((*(pci_priv)).driver_ops).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_remove\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"driver_ops is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_pci_stop_time_sync_update(pci_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (((*((*(pci_priv)).driver_ops)).remove).unwrap_unchecked())((*(pci_priv)).pci_dev);
        clear_bit((((8 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } else {
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            complete((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion));
            (((*((*(pci_priv)).driver_ops)).shutdown).unwrap_unchecked())((*(pci_priv)).pci_dev);
        } else {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                ret = (((*((*(pci_priv)).driver_ops)).idle_shutdown).unwrap_unchecked())((*(pci_priv)).pci_dev);
                if ((ret) == (((11 as i32)).wrapping_neg())) {
                    clear_bit((((7 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    return ret;
                }
            }
        }
    }
    (*(plat_priv)).get_info_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(plat_priv)).get_info_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32) -> i32>::None);
    (*(plat_priv)).get_driver_async_data_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(plat_priv)).get_driver_async_data_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u16, *mut core::ffi::c_void, i32) -> i32>::None);
    return (0 as i32);
}

// source line 3840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_call_driver_modem_status(mut pci_priv: *mut cnss_pci_data, mut modem_current_status: i32) -> i32 {
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    driver_ops = (*(pci_priv)).driver_ops;
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(!(driver_ops).is_null()))))) || ((!(((*(driver_ops)).modem_status).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (((*(driver_ops)).modem_status).unwrap_unchecked())((*(pci_priv)).pci_dev, modem_current_status);
    return (0 as i32);
}

// source line 3861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_fmd_status(mut pci_priv: *mut cnss_pci_data, mut fmd_status: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (fmd_status) != 0 {
        ret = cnss_pci_fmd_enable(pci_priv);
        cnss_fmd_mhi_report_error(pci_priv);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fmd_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Update FMD status to PCI: %d ret: %d\n\0".as_ptr()) as *mut u8), fmd_status, ret);
    }
    return (0 as i32);
}

// source line 3875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_update_status(mut pci_priv: *mut cnss_pci_data, mut status: u32) -> i32 {
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    driver_ops = (*(pci_priv)).driver_ops;
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(!(driver_ops).is_null()))))) || ((!(((*(driver_ops)).update_status).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Update driver status: %d\n\0".as_ptr()) as *mut u8), status);
    (((*(driver_ops)).update_status).unwrap_unchecked())((*(pci_priv)).pci_dev, status);
    return (0 as i32);
}

// source line 3898
unsafe extern "C" fn cnss_pci_misc_reg_dump(mut pci_priv: *mut cnss_pci_data, mut misc_reg: *mut cnss_misc_reg, mut misc_reg_size: u32, mut reg_name: *mut u8) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut do_force_wake_put: bool = false;
    let mut i: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    '__lbl_force_wake_put: {
        plat_priv = (*(pci_priv)).plat_priv;
        do_force_wake_put = ((1 as i32)) != 0;
        if (!(!(misc_reg).is_null())) {
            return;
        }
        if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
            return;
        }
        if (cnss_pci_check_link_status(pci_priv)) != 0 {
            return;
        }
        if (cnss_pci_force_wake_get(pci_priv)) != 0 {
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                return;
            }
            do_force_wake_put = ((0 as i32)) != 0;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_misc_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump %s registers\n\0".as_ptr()) as *mut u8), reg_name);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (misc_reg_size))) { break '__kf_loop_1; }
                if (!((((generic_test_bit((*(pci_priv)).misc_reg_dev_mask, (((((&raw mut ((*(misc_reg).wrapping_offset((i) as isize))).dev_mask)) as *mut u64)) as *const u64))) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                if (((*(misc_reg).wrapping_offset((i) as isize))).wr) != 0 {
                    if ((((((*(misc_reg).wrapping_offset((i) as isize))).offset) == ((((14352392 as i32)) as u32)))) && (((i) >= ((1 as i32))))) {
                        ((*(misc_reg).wrapping_offset((i) as isize))).val = (((((32 as i32)) as u32)) | (((*(misc_reg).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).val));
                    }
                    if (cnss_pci_reg_write(pci_priv, ((*(misc_reg).wrapping_offset((i) as isize))).offset, ((*(misc_reg).wrapping_offset((i) as isize))).val)) != 0 {
                        break '__lbl_force_wake_put;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_misc_reg_dump\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Write 0x%X to 0x%X\n\0".as_ptr()) as *mut u8), ((*(misc_reg).wrapping_offset((i) as isize))).val, ((*(misc_reg).wrapping_offset((i) as isize))).offset);
                } else {
                    if (cnss_pci_reg_read(pci_priv, ((*(misc_reg).wrapping_offset((i) as isize))).offset, (((&raw mut ((*(misc_reg).wrapping_offset((i) as isize))).val)) as *mut u32))) != 0 {
                        break '__lbl_force_wake_put;
                    }
                }
            }
        }
    } // label: force_wake_put
    if do_force_wake_put {
        cnss_pci_force_wake_put(pci_priv);
    }
}

// source line 3958
unsafe extern "C" fn cnss_pci_dump_misc_reg(mut pci_priv: *mut cnss_pci_data) {
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_pci_misc_reg_dump(pci_priv, (*(pci_priv)).wcss_reg, (((64 as u64)) as u32), ((b"wcss\0".as_ptr()) as *mut u8));
    cnss_pci_misc_reg_dump(pci_priv, (*(pci_priv)).pcie_reg, (((45 as u64)) as u32), ((b"pcie\0".as_ptr()) as *mut u8));
    cnss_pci_misc_reg_dump(pci_priv, (*(pci_priv)).wlaon_reg, (((131 as u64)) as u32), ((b"wlaon\0".as_ptr()) as *mut u8));
    cnss_pci_misc_reg_dump(pci_priv, (*(pci_priv)).syspm_reg, (((13 as u64)) as u32), ((b"syspm\0".as_ptr()) as *mut u8));
}

// source line 3976
unsafe extern "C" fn cnss_pci_dump_shadow_reg(mut pci_priv: *mut cnss_pci_data) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut array_size: i32 = 0 as i32;
    let mut reg_offset: u32 = 0 as u32;
    let mut do_force_wake_put: bool = false;
    let mut _flags: u64 = 0 as u64;
    '__lbl_force_wake_put: {
        j = (0 as i32);
        array_size = (79 as i32);
        do_force_wake_put = ((1 as i32)) != 0;
        if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
            return;
        }
        if (cnss_pci_check_link_status(pci_priv)) != 0 {
            return;
        }
        if (!(!((*(pci_priv)).debug_reg).is_null())) {
            (*(pci_priv)).debug_reg = ((devm_kzalloc((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((8u64)).wrapping_mul(((array_size) as u64))), (3264 as u32))) as *mut cnss_pci_debug_reg);
            if (!(!((*(pci_priv)).debug_reg).is_null())) {
                return;
            }
        }
        if (cnss_pci_force_wake_get(pci_priv)) != 0 {
            do_force_wake_put = ((0 as i32)) != 0;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_shadow_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump shadow registers\n\0".as_ptr()) as *mut u8));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
                if !(((i) < ((36 as i32)))) { break '__kf_loop_1; }
                reg_offset = (((((2300 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
                ((*((*(pci_priv)).debug_reg).wrapping_offset((j) as isize))).offset = reg_offset;
                if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut ((*((*(pci_priv)).debug_reg).wrapping_offset((j) as isize))).val)) as *mut u32))) != 0 {
                    break '__lbl_force_wake_put;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old } }; }
                if !(((i) < ((43 as i32)))) { break '__kf_loop_2; }
                reg_offset = (((((31477760 as i32)).wrapping_add(((i).wrapping_mul((4 as i32)))))) as u32);
                ((*((*(pci_priv)).debug_reg).wrapping_offset((j) as isize))).offset = reg_offset;
                if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut ((*((*(pci_priv)).debug_reg).wrapping_offset((j) as isize))).val)) as *mut u32))) != 0 {
                    break '__lbl_force_wake_put;
                }
            }
        }
    } // label: force_wake_put
    if do_force_wake_put {
        cnss_pci_force_wake_put(pci_priv);
    }
}

// source line 4022
unsafe extern "C" fn cnss_qca6174_powerup(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        '__lbl_power_off: {
            '__lbl_suspend_link: {
                ret = (0 as i32);
                plat_priv = (*(pci_priv)).plat_priv;
                ret = cnss_power_on_device(plat_priv, ((0 as i32)) != 0);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6174_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to power on device, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                ret = cnss_resume_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6174_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_power_off;
                }
                ret = cnss_pci_call_driver_probe(pci_priv);
                if (ret) != 0 {
                    break '__lbl_suspend_link;
                }
                return (0 as i32);
            } // label: suspend_link
            cnss_suspend_pci_link(pci_priv);
        } // label: power_off
        cnss_power_off_device(plat_priv);
    } // label: out
    return ret;
    0 as i32
}

// source line 4052
unsafe extern "C" fn cnss_qca6174_shutdown(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        plat_priv = (*(pci_priv)).plat_priv;
        cnss_pci_pm_runtime_resume(pci_priv);
        ret = cnss_pci_call_driver_remove(pci_priv);
        if ((ret) == (((11 as i32)).wrapping_neg())) {
            break '__lbl_out;
        }
        cnss_request_bus_bandwidth((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), (0 as i32));
        cnss_pci_set_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
        cnss_pci_set_auto_suspended(((pci_priv) as *mut core::ffi::c_void), (0 as i32));
        ret = cnss_suspend_pci_link(pci_priv);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6174_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
        }
        cnss_power_off_device(plat_priv);
        clear_bit((((5 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        clear_bit((((7 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 4081
unsafe extern "C" fn cnss_qca6174_crash_shutdown(mut pci_priv: *mut cnss_pci_data) {
    if ((!((*(pci_priv)).driver_ops).is_null()) && (((*((*(pci_priv)).driver_ops)).crash_shutdown).is_some())) {
        (((*((*(pci_priv)).driver_ops)).crash_shutdown).unwrap_unchecked())((*(pci_priv)).pci_dev);
    }
}

// source line 4087
unsafe extern "C" fn cnss_qca6174_ramdump(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut ramdump_info: *mut cnss_ramdump_info = (((&raw mut (*(plat_priv)).ramdump_info)) as *mut cnss_ramdump_info);
    if (!(((*(ramdump_info)).ramdump_size) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    return cnss_do_ramdump(plat_priv);
}

// source line 4156
unsafe extern "C" fn cnss_enable_pcie_device(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return (0 as i32);
}

// source line 4161
unsafe extern "C" fn cnss_disable_pcie_device(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return (0 as i32);
}

// source line 4167
unsafe extern "C" fn cnss_qca6290_powerup(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut timeout: u32 = 0 as u32;
    let mut mhi_force_power_off: bool = false;
    let mut retry: i32 = 0 as i32;
    let mut bt_en_gpio: i32 = 0 as i32;
    let mut sw_ctrl_gpio: i32 = 0 as i32;
    let mut wlan_sw_ctrl_gpio: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                plat_priv = (*(pci_priv)).plat_priv;
                mhi_force_power_off = ((0 as i32)) != 0;
                retry = (0 as i32);
                bt_en_gpio = ((*(plat_priv)).pinctrl_info).bt_en_gpio;
                sw_ctrl_gpio = ((*(plat_priv)).pinctrl_info).sw_ctrl_gpio;
                wlan_sw_ctrl_gpio = ((*(plat_priv)).pinctrl_info).wlan_sw_ctrl_gpio;
                if (!(!((*(pci_priv)).mhi_ctrl).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"mhi not initiated, exit\n\0".as_ptr()) as *mut u8), ret);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((*(plat_priv)).ramdump_info_v2).dump_data_valid) != 0 {
                    cnss_pci_clear_dump_info(pci_priv);
                    cnss_pci_power_off_mhi(pci_priv, ((0 as i32)) != 0);
                    cnss_suspend_pci_link(pci_priv);
                    cnss_pci_deinit_mhi(pci_priv);
                    cnss_power_off_device(plat_priv);
                }
                (*(pci_priv)).qmi_send_usage_count = (0 as u32);
                (*(plat_priv)).power_up_error = (0 as i32);
                if (((((((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32)))) && ((((cnss_is_device_powered_on(plat_priv)) as i32)) != 0))) && ((((((*(pci_priv)).pci_link_state) as i32)) == ((1 as i32))))) {
                    ret = cnss_enable_pcie_device(pci_priv);
                    if (ret) != 0 {
                        __kforge_lbl = 5; continue '__kforge_sm;
                    } else {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = cnss_power_on_device(plat_priv, ((0 as i32)) != 0);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to power on device, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                ret = cnss_resume_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Values of SW_CTRL GPIO: %d WLAN_SW_CTRL_GPIO: %d \n\0".as_ptr()) as *mut u8), cnss_get_input_gpio_value(plat_priv, sw_ctrl_gpio), cnss_get_input_gpio_value(plat_priv, wlan_sw_ctrl_gpio));
                    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore PCI link resume failure\n\0".as_ptr()) as *mut u8));
                        ret = (0 as i32);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    if ((((ret) == (((11 as i32)).wrapping_neg()))) && ((({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((4 as i32))))) {
                        cnss_power_off_device(plat_priv);
                        if ((retry) == ((4 as i32))) {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry #%d. Set BT_EN GPIO(%u) low\n\0".as_ptr()) as *mut u8), retry, bt_en_gpio);
                            if ((bt_en_gpio) >= ((0 as i32))) {
                                gpio_direction_output(((bt_en_gpio) as u32), (0 as i32));
                            }
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BT_EN GPIO val: %d\n\0".as_ptr()) as *mut u8), gpio_get_value(((bt_en_gpio) as u32)));
                        }
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry to resume PCI link #%d\n\0".as_ptr()) as *mut u8), retry);
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Value of SW_CTRL GPIO: %d\n\0".as_ptr()) as *mut u8), cnss_get_input_gpio_value(plat_priv, sw_ctrl_gpio));
                        msleep((((((500 as i32)).wrapping_mul(retry))) as u32));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4246 as i32));
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: power_on_done
            2 => {
                cnss_pci_set_wlaon_pwr_ctrl(pci_priv, ((0 as i32)) != 0, ((0 as i32)) != 0, ((0 as i32)) != 0);
                if (((*(plat_priv)).pwr_ctrl_mode) == ((((2 as i32)) as u32))) {
                    cnss_pci_dev_warm_reset(pci_priv, ((1 as i32)) != 0);
                }
                timeout = cnss_get_timeout(plat_priv, (0 as u32));
                ret = cnss_pci_start_mhi(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Failed to start MHI, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    if (((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!(((*(pci_priv)).pci_link_down_ind) != 0))))) && ((timeout) != 0)) {
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            {
                                {
                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4264 as i32));
                                    { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_cnss2_pci_14();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                                }
                            }
                            mhi_force_power_off = ((1 as i32)) != 0;
                        } else {
                            cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (0 as u32));
                            return (0 as i32);
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    clear_bit((((10 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    return (0 as i32);
                }
                cnss_set_pin_connect_status(plat_priv);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    ret = cnss_pci_call_driver_probe(pci_priv);
                    if (ret) != 0 {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                } else {
                    if (timeout) != 0 {
                        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                            { let __old = timeout; let __nv = __old.wrapping_add((((60000 as i32)) as u32)); timeout = __nv; __nv };
                        } else {
                            { let __old = timeout; let __nv = __old.wrapping_add((((30000 as i32)) as u32)); timeout = __nv; __nv };
                        }
                        mod_timer((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(timeout))));
                    }
                }
                return (0 as i32);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: stop_mhi
            3 => {
                cnss_pci_set_wlaon_pwr_ctrl(pci_priv, ((0 as i32)) != 0, ((1 as i32)) != 0, ((1 as i32)) != 0);
                cnss_pci_power_off_mhi(pci_priv, mhi_force_power_off);
                cnss_suspend_pci_link(pci_priv);
                cnss_pci_deinit_mhi(pci_priv);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: power_off
            4 => {
                cnss_power_off_device(plat_priv);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: out
            5 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4310
unsafe extern "C" fn cnss_qca6290_shutdown(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut do_force_wake: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_skip_power_off: {
            ret = (0 as i32);
            plat_priv = (*(pci_priv)).plat_priv;
            do_force_wake = (1 as i32);
            cnss_pci_pm_runtime_resume(pci_priv);
            ret = cnss_pci_call_driver_remove(pci_priv);
            if ((ret) == (((11 as i32)).wrapping_neg())) {
                break '__lbl_out;
            }
            cnss_request_bus_bandwidth((((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device), (0 as i32));
            cnss_pci_set_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            cnss_pci_set_auto_suspended(((pci_priv) as *mut core::ffi::c_void), (0 as i32));
            if ((((((((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((((((*(plat_priv)).xdump_helper).dumping_bt_over_wl) as i32)) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                __cnss_del_rddm_timer(pci_priv, ((b"cnss_qca6290_shutdown\0".as_ptr()) as *const u8), (4334 as i32));
                ret = cnss_pci_collect_dump_info(pci_priv, ((0 as i32)) != 0);
                if (!(((*(plat_priv)).recovery_enabled) != 0)) {
                    {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4338 as i32));
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_15();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    }
                }
            }
            if (!(cnss_is_device_powered_on(plat_priv))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_shutdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device is already powered off, ignore\n\0".as_ptr()) as *mut u8));
                break '__lbl_skip_power_off;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                do_force_wake = (0 as i32);
            }
            cnss_pci_set_wlaon_pwr_ctrl(pci_priv, ((0 as i32)) != 0, ((1 as i32)) != 0, (do_force_wake) != 0);
            if (((*(plat_priv)).ramdump_info_v2).dump_data_valid) != 0 {
                break '__lbl_skip_power_off;
            }
            set_bit((((29 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            if (*(plat_priv)).pm_suspend_in_progress {
                cnss_pci_power_off_mhi(pci_priv, ((0 as i32)) != 0);
                ret = cnss_disable_pcie_device(pci_priv);
                if (ret) != 0 {
                    break '__lbl_out;
                }
                cnss_pci_deinit_mhi(pci_priv);
                break '__lbl_skip_power_off;
            } else {
                cnss_pci_power_off_mhi(pci_priv, ((0 as i32)) != 0);
                if (((*(plat_priv)).pwr_ctrl_mode) == ((((2 as i32)) as u32))) {
                    cnss_pci_dev_warm_reset(pci_priv, ((0 as i32)) != 0);
                }
                ret = cnss_suspend_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                }
                cnss_pci_deinit_mhi(pci_priv);
                cnss_power_off_device(plat_priv);
            }
        } // label: skip_power_off
        (*(pci_priv)).remap_window = (0 as u32);
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            clear_bit((((11 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            (*(pci_priv)).pci_link_down_ind = (0 as u8);
        }
        clear_bit((((5 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        clear_bit((((7 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        memset((((((&raw mut (print_optimize))) as *mut cnss_print_optimize)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 4399
unsafe extern "C" fn cnss_qca6290_crash_shutdown(mut pci_priv: *mut cnss_pci_data) {
    let mut ret: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    set_bit((((18 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_qca6290_crash_shutdown\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Crash shutdown with driver_state 0x%lx\n\0".as_ptr()) as *mut u8), (*(plat_priv)).driver_state);
    cnss_read_gpio_status_on_link_down(plat_priv);
    ret = cnss_pci_collect_dump_info(pci_priv, ((1 as i32)) != 0);
    clear_bit((((18 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
}

// source line 4413
unsafe extern "C" fn cnss_qca6290_ramdump(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut info_v2: *mut cnss_ramdump_info_v2 = (((&raw mut (*(plat_priv)).ramdump_info_v2)) as *mut cnss_ramdump_info_v2);
    let mut dump_data: *mut cnss_dump_data = (((&raw mut (*(info_v2)).dump_data)) as *mut cnss_dump_data);
    let mut dump_seg: *mut cnss_dump_seg = (((*(info_v2)).dump_data_vaddr) as *mut cnss_dump_seg);
    let mut ret: i32 = (0 as i32);
    if (((((!(((*(info_v2)).dump_data_valid) != 0))) || ((!(!(dump_seg).is_null()))))) || ((((*(dump_data)).nentries) == ((0 as i32))))) {
        return (0 as i32);
    }
    ret = cnss_do_elf_ramdump(plat_priv);
    cnss_pci_clear_dump_info(pci_priv);
    cnss_pci_power_off_mhi(pci_priv, ((0 as i32)) != 0);
    cnss_suspend_pci_link(pci_priv);
    cnss_pci_deinit_mhi(pci_priv);
    cnss_power_off_device(plat_priv);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_caldb_rddm_reuse(plat_priv, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 4439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_dev_powerup(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            ret = cnss_qca6174_powerup(pci_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            ret = cnss_qca6290_powerup(pci_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_powerup\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device_id found: 0x%x\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            ret = ((19 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 4472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_dev_shutdown(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            ret = cnss_qca6174_shutdown(pci_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            ret = cnss_qca6290_shutdown(pci_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device_id found: 0x%x\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            ret = ((19 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 4505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_dev_crash_shutdown(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_crash_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            cnss_qca6174_crash_shutdown(pci_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            cnss_qca6290_crash_shutdown(pci_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_crash_shutdown\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device_id found: 0x%x\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            ret = ((19 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 4538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_dev_ramdump(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            ret = cnss_qca6174_ramdump(pci_priv);
            break '__kf_sw_1;
        },
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            ret = cnss_qca6290_ramdump(pci_priv);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dev_ramdump\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown device_id found: 0x%x\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            ret = ((19 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 4571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_is_drv_connected(mut dev: *mut device) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return (((*(pci_priv)).drv_connected_last) as i32);
}

// source line 4582
unsafe extern "C" fn cnss_wlan_reg_driver_work(mut work: *mut work_struct) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut cal_info: *mut cnss_cal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_cal_info);
    let mut timeout: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_reg_driver: {
        plat_priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((720 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_plat_data) };
        pci_priv = (((*(plat_priv)).bus_priv) as *mut cnss_pci_data);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((32 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((32 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"RADIO OFF received from FW, avoid register driver\n\0".as_ptr()) as *mut u8));
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_reg_driver;
        } else {
            if ((*(plat_priv)).charger_mode) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Ignore calibration timeout in charger mode\n\0".as_ptr()) as *mut u8));
                return;
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                timeout = cnss_get_timeout(plat_priv, (((3 as i32)) as u32));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"File system not ready to start calibration. Wait for %ds..\n\0".as_ptr()) as *mut u8), { let __a: u32 = timeout; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
                schedule_delayed_work((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work), msecs_to_jiffies(timeout));
                return;
            }
            cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
            if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout waiting for calibration to complete\n\0".as_ptr()) as *mut u8));
                {
                    {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4621 as i32));
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_16();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    }
                }
            }
            cal_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_cal_info);
            if (!(!(cal_info).is_null())) {
                return;
            }
            (*(cal_info)).cal_status = (((1 as i32)) as u32);
            cnss_driver_event_post(plat_priv, (((6 as i32)) as u32), (0 as u32), ((cal_info) as *mut core::ffi::c_void));
        }
    } // label: reg_driver
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_reg_driver_work\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot/Shutdown is in progress, ignore register driver\n\0".as_ptr()) as *mut u8));
        return;
    }
    reinit_completion((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
    cnss_driver_event_post(plat_priv, (((7 as i32)) as u32), (0 as u32), (((*(pci_priv)).driver_ops) as *mut core::ffi::c_void));
}

// source line 4643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_register_driver(mut driver_ops: *mut cnss_wlan_driver) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut id_table: *const pci_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const pci_device_id);
    let mut timeout: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_register_driver: {
        ret = (0 as i32);
        id_table = (*(driver_ops)).id_table;
        if (!(cnss_check_driver_loading_allowed())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"No cnss2 dtsi entry present\0".as_ptr()) as *mut u8));
            return ((19 as i32)).wrapping_neg();
        }
        plat_priv = cnss_get_plat_priv_when_register_driver(driver_ops);
        if (!(!(plat_priv).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"plat_priv is not ready for register driver\n\0".as_ptr()) as *mut u8));
            return ((11 as i32)).wrapping_neg();
        }
        pci_priv = (((*(plat_priv)).bus_priv) as *mut cnss_pci_data);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((24 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            '__kf_loop_1: while ((!(id_table).is_null()) && (((*(id_table)).device) != 0)) {
                if (((*(plat_priv)).device_id) == ((((*(id_table)).device) as u64))) {
                    if (((((*(plat_priv)).device_id) == ((((4359 as i32)) as u64)))) && ((((*(driver_ops)).chip_version) != ((((2 as i32)) as u32))))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN HW disabled. kiwi_v2 only supported\n\0".as_ptr()) as *mut u8));
                        return ((19 as i32)).wrapping_neg();
                    }
                    if (((((*(plat_priv)).device_id) == ((((4366 as i32)) as u64)))) && ((((*(driver_ops)).chip_version) != ((((2 as i32)) as u32))))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN HW disabled. peach_v2 only supported\n\0".as_ptr()) as *mut u8));
                        return ((19 as i32)).wrapping_neg();
                    }
                    if (((((*(plat_priv)).device_id) == ((((4369 as i32)) as u64)))) && ((((*(driver_ops)).chip_version) != ((((2 as i32)) as u32))))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WLAN HW disabled. fig_v2 only supported\n\0".as_ptr()) as *mut u8));
                        return ((19 as i32)).wrapping_neg();
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLAN register driver deferred for device ID: 0x%x due to HW disable\n\0".as_ptr()) as *mut u8), (*(id_table)).device);
                    (*(plat_priv)).driver_ops = driver_ops;
                    return (0 as i32);
                }
                { let __old = id_table; let __nv = (__old).wrapping_offset(1); id_table = __nv; __old };
            }
            return ((19 as i32)).wrapping_neg();
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"pci probe not yet done for register driver\n\0".as_ptr()) as *mut u8));
            return ((11 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Driver has already registered\n\0".as_ptr()) as *mut u8));
            return ((17 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot/Shutdown is in progress, ignore register driver\n\0".as_ptr()) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((32 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((32 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLAN register driver rejected for RADIO OFF\n\0".as_ptr()) as *mut u8));
            return (0 as i32);
        }
        if (((!(!(id_table).is_null()))) || ((!((pci_dev_present(id_table)) != 0)))) {
            id_table = (*(driver_ops)).id_table;
            '__kf_loop_2: while ((!(id_table).is_null()) && (((*(id_table)).vendor) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Host driver is built for PCIe device ID 0x%x\n\0".as_ptr()) as *mut u8), (*(id_table)).device);
                { let __old = id_table; let __nv = (__old).wrapping_offset(1); id_table = __nv; __old };
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Enumerated PCIe device id is 0x%x, reject unsupported driver\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            return ((19 as i32)).wrapping_neg();
        }
        if (((((*(driver_ops)).chip_version) != ((0 as u32)))) && ((((*(driver_ops)).chip_version) != (((*(plat_priv)).device_version).major_version)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Driver built for chip ver 0x%x, enumerated ver 0x%x, reject unsupported driver\n\0".as_ptr()) as *mut u8), (*(driver_ops)).chip_version, ((*(plat_priv)).device_version).major_version);
            return ((19 as i32)).wrapping_neg();
        }
        set_bit((((23 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        if (((((*(plat_priv)).device_id) == ((((4354 as i32)) as u64)))) && (((*(driver_ops)).get_driver_mode).is_some())) {
            (*(plat_priv)).driver_mode = (((*(driver_ops)).get_driver_mode).unwrap_unchecked())();
            cnss_pci_update_fw_name(pci_priv);
        }
        if (((!((*(plat_priv)).cbc_enabled))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            break '__lbl_register_driver;
        }
        (*(pci_priv)).driver_ops = driver_ops;
        timeout = cnss_get_timeout(plat_priv, (((3 as i32)) as u32));
        {
            {
                {
                    __init_work((((&raw mut (*((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                    (*((((&raw mut (*((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(cnss_wlan_reg_driver_work);
                }
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        schedule_delayed_work((((&raw mut (*(plat_priv)).wlan_reg_driver_work)) as *mut delayed_work), msecs_to_jiffies(timeout));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_register_driver\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WLAN register driver deferred for Calibration\n\0".as_ptr()) as *mut u8));
        return (0 as i32);
    } // label: register_driver
    reinit_completion((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion));
    ret = cnss_driver_event_post(plat_priv, (((7 as i32)) as u32), (((5 as u64)) as u32), ((driver_ops) as *mut core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4769
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_unregister_driver(mut driver_ops: *mut cnss_wlan_driver) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = 0 as i32;
    let mut timeout: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __ret_warn_on__1: i32 = 0 as i32;
    '__lbl_skip_wait_recovery: {
        '__lbl_skip_wait_power_up: {
            ret = (0 as i32);
            plat_priv = cnss_get_plat_priv_when_unregister_driver(driver_ops);
            if (!(!(plat_priv).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_unregister_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
                return;
            }
            mutex_lock((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex));
            if (((*(plat_priv)).device_id) == ((((62 as i32)) as u64))) {
                break '__lbl_skip_wait_power_up;
            }
            timeout = cnss_get_timeout(plat_priv, (((4 as i32)) as u32));
            ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).power_up_complete)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
            if (!((ret) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_unregister_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout (%ums) waiting for driver power up to complete\n\0".as_ptr()) as *mut u8), timeout);
                {
                    {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_unregister_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4792 as i32));
                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_17();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    }
                }
            }
        } // label: skip_wait_power_up
        if (((((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))))) && ((!((cnss_pci_is_rddm_state(plat_priv)) != 0)))) {
            break '__lbl_skip_wait_recovery;
        }
        reinit_completion((((&raw mut (*(plat_priv)).recovery_complete)) as *mut completion));
        timeout = cnss_get_timeout(plat_priv, (((6 as i32)) as u32));
        ret = ((wait_for_completion_timeout((((&raw mut (*(plat_priv)).recovery_complete)) as *mut completion), msecs_to_jiffies(timeout))) as i32);
        if (!((ret) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_unregister_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout (%ums) waiting for recovery to complete\n\0".as_ptr()) as *mut u8), timeout);
            {
                {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_unregister_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (4808 as i32));
                    { let mut __ret_warn_on__1: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on__1) != 0) {
    __kabi_asm_cnss2_pci_18();
}
((core::hint::unlikely((__ret_warn_on__1) != 0)) as i64) };
                }
            }
        }
    } // label: skip_wait_recovery
    cnss_driver_event_post(plat_priv, (((8 as i32)) as u32), (((5 as u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    mutex_unlock((((&raw mut (*(plat_priv)).driver_ops_lock)) as *mut mutex));
}

// source line 4820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_register_driver_hdlr(mut pci_priv: *mut cnss_pci_data, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_register_driver_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Reboot or shutdown is in progress, ignore register driver\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    set_bit((((4 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    (*(pci_priv)).driver_ops = ((data) as *mut cnss_wlan_driver);
    ret = cnss_pci_dev_powerup(pci_priv);
    if (ret) != 0 {
        clear_bit((((4 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
        (*(pci_priv)).driver_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    } else {
        set_bit((((26 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    }
    return ret;
}

// source line 4845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_unregister_driver_hdlr(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    set_bit((((5 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_pci_dev_shutdown(pci_priv);
    (*(pci_priv)).driver_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    clear_bit((((26 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 4861
unsafe extern "C" fn cnss_pci_suspend_driver(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut driver_ops: *mut cnss_wlan_driver = (*(pci_priv)).driver_ops;
    let mut ret: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut state: pm_message = { let mut __init: pm_message = core::mem::zeroed();
__init.event = (2 as i32);
__init };
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (!(driver_ops).is_null()))) && (((*(driver_ops)).suspend).is_some())) {
        ret = (((*(driver_ops)).suspend).unwrap_unchecked())(pci_dev, state);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend host driver, err = %d\n\0".as_ptr()) as *mut u8), ret);
            ret = ((11 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 4883
unsafe extern "C" fn cnss_pci_resume_driver(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    let mut driver_ops: *mut cnss_wlan_driver = (*(pci_priv)).driver_ops;
    let mut ret: i32 = (0 as i32);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (!(driver_ops).is_null()))) && (((*(driver_ops)).resume).is_some())) {
        ret = (((*(driver_ops)).resume).unwrap_unchecked())(pci_dev);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_resume_driver\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume host driver, err = %d\n\0".as_ptr()) as *mut u8), ret);
        }
    }
    return ret;
}

// source line 4903
unsafe extern "C" fn cnss_pci_set_power_state(mut pci_dev: *mut pci_dev, mut state: i32) {
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_power_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci dev is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    ret = pci_set_power_state(pci_dev, state);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_set_power_state\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set power state %d, err = %d\n\0".as_ptr()) as *mut u8), state, ret);
    }
}

// source line 4929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_suspend_bus(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_resume_mhi: {
            '__lbl_skip_disable_pci: {
                pci_dev = (*(pci_priv)).pci_dev;
                ret = (0 as i32);
                if (((((*(pci_priv)).pci_link_state) as i32)) == ((0 as i32))) {
                    break '__lbl_out;
                }
                if (cnss_pci_set_mhi_state(pci_priv, (((6 as i32)) as u32))) != 0 {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if ((*(pci_priv)).drv_connected_last) != 0 {
                    break '__lbl_skip_disable_pci;
                }
                pci_clear_master(pci_dev);
                cnss_set_pci_config_space(pci_priv, ((1 as i32)) != 0);
                pci_disable_device(pci_dev);
                cnss_pci_set_power_state(pci_dev, (3 as i32));
            } // label: skip_disable_pci
            if (cnss_set_pci_link(pci_priv, ((0 as i32)) != 0)) != 0 {
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_resume_mhi;
            }
            (*(pci_priv)).pci_link_state = (0 as u8);
            return (0 as i32);
        } // label: resume_mhi
        if (!((pci_is_enabled(pci_dev)) != 0)) {
            if (pci_enable_device(pci_dev)) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable PCI device\n\0".as_ptr()) as *mut u8));
            }
        }
        if !((*(pci_priv)).saved_state).is_null() {
            cnss_set_pci_config_space(pci_priv, ((0 as i32)) != 0);
        }
        pci_set_master(pci_dev);
        cnss_pci_set_mhi_state(pci_priv, (((7 as i32)) as u32));
    } // label: out
    return ret;
    0 as i32
}

// source line 4971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_resume_bus(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_skip_enable_pci: {
            pci_dev = (*(pci_priv)).pci_dev;
            ret = (0 as i32);
            if (((((*(pci_priv)).pci_link_state) as i32)) == ((1 as i32))) {
                break '__lbl_out;
            }
            if (cnss_set_pci_link(pci_priv, ((1 as i32)) != 0)) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_resume_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Failed to resume PCI link from suspend\n\0".as_ptr()) as *mut u8));
                cnss_pci_link_down((((&raw mut (*(pci_dev)).dev)) as *mut device));
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            (*(pci_priv)).pci_link_state = (((1 as i32)) as u8);
            if ((*(pci_priv)).drv_connected_last) != 0 {
                break '__lbl_skip_enable_pci;
            }
            ret = pci_enable_device(pci_dev);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_resume_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable PCI device, err = %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            if !((*(pci_priv)).saved_state).is_null() {
                cnss_set_pci_config_space(pci_priv, ((0 as i32)) != 0);
            }
            pci_set_master(pci_dev);
        } // label: skip_enable_pci
        if (cnss_pci_set_mhi_state(pci_priv, (((7 as i32)) as u32))) != 0 {
            ret = ((11 as i32)).wrapping_neg();
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5010
unsafe extern "C" fn cnss_pci_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut suspend: bool = false;
    '__lbl_out: {
        '__lbl_clear_flag: {
            '__lbl_resume_driver: {
                ret = (0 as i32);
                pci_dev = to_pci_dev(((dev) as *const device));
                pci_priv = cnss_get_pci_priv(pci_dev);
                if (!(!(pci_priv).is_null())) {
                    break '__lbl_out;
                }
                plat_priv = (*(pci_priv)).plat_priv;
                if (!(!(plat_priv).is_null())) {
                    break '__lbl_out;
                }
                if (!(cnss_is_device_powered_on(plat_priv))) {
                    break '__lbl_out;
                }
                if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
                    break '__lbl_out;
                }
                if ((((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if (((*(pci_priv)).mhi_state) == ((0 as u64))) {
                    suspend = cnss_should_suspend_pwroff(pci_dev);
                    if (!(suspend)) {
                        ret = cnss_suspend_pci_link(pci_priv);
                        if (ret) != 0 {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                        }
                        cnss_power_off_device(plat_priv);
                        break '__lbl_out;
                    }
                }
                if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((((*(pci_priv)).drv_supported) as i32)) != 0)) {
                    (*(pci_priv)).drv_connected_last = ((cnss_pci_get_drv_connected(((pci_priv) as *mut core::ffi::c_void))) as u8);
                    if (!(((*(pci_priv)).drv_connected_last) != 0)) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Firmware does not support non-DRV suspend, reject\n\0".as_ptr()) as *mut u8));
                        ret = ((11 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                }
                set_bit((((15 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                ret = cnss_pci_suspend_driver(pci_priv);
                if (ret) != 0 {
                    break '__lbl_clear_flag;
                }
                if (!(((*(pci_priv)).disable_pc) != 0)) {
                    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                    ret = cnss_pci_suspend_bus(pci_priv);
                    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                    if (ret) != 0 {
                        break '__lbl_resume_driver;
                    }
                } else {
                    if (*(plat_priv)).rc_pm_control {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"disable_pc enabled, saving pci state\n\0".as_ptr()) as *mut u8));
                        ret = pci_save_state(pci_dev);
                        if (ret) != 0 {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"failed to save pci state\n\0".as_ptr()) as *mut u8));
                            break '__lbl_clear_flag;
                        }
                    }
                }
                cnss_pci_set_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void), ((0 as i32)) != 0);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"WoW Entry. pcie_time_sync_offset = %llu\0".as_ptr()) as *mut u8), (*(plat_priv)).pcie_time_sync_offset);
                return (0 as i32);
            } // label: resume_driver
            cnss_pci_resume_driver(pci_priv);
        } // label: clear_flag
        (*(pci_priv)).drv_connected_last = (0 as u8);
        clear_bit((((15 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 5113
unsafe extern "C" fn cnss_pci_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        '__lbl_clear_flag: {
            ret = (0 as i32);
            pci_dev = to_pci_dev(((dev) as *const device));
            pci_priv = cnss_get_pci_priv(pci_dev);
            if (!(!(pci_priv).is_null())) {
                break '__lbl_out;
            }
            plat_priv = (*(pci_priv)).plat_priv;
            if (!(!(plat_priv).is_null())) {
                break '__lbl_out;
            }
            if ((*(pci_priv)).pci_link_down_ind) != 0 {
                break '__lbl_out;
            }
            if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
                (*(pci_priv)).pci_link_state = (((1 as i32)) as u8);
                break '__lbl_out;
            }
            if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
                break '__lbl_out;
            }
            if (!(((*(pci_priv)).disable_pc) != 0)) {
                mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                ret = cnss_pci_resume_bus(pci_priv);
                mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                if (ret) != 0 {
                    break '__lbl_clear_flag;
                }
            }
            ret = cnss_pci_resume_driver(pci_priv);
        } // label: clear_flag
        (*(pci_priv)).drv_connected_last = (0 as u8);
        clear_bit((((15 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    } // label: out
    return ret;
    0 as i32
}

// source line 5157
unsafe extern "C" fn cnss_pci_suspend_late(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        pci_dev = to_pci_dev(((dev) as *const device));
        pci_priv = cnss_get_pci_priv(pci_dev);
        if (!(!(pci_priv).is_null())) {
            break '__lbl_out;
        }
        if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
            break '__lbl_out;
        }
        plat_priv = (*(pci_priv)).plat_priv;
        if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
            (*(pci_priv)).pci_link_state = (0 as u8);
            cnss_power_off_device(plat_priv);
            break '__lbl_out;
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5181
unsafe extern "C" fn cnss_pci_resume_early(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        pci_dev = to_pci_dev(((dev) as *const device));
        pci_priv = cnss_get_pci_priv(pci_dev);
        if (!(!(pci_priv).is_null())) {
            break '__lbl_out;
        }
        plat_priv = (*(pci_priv)).plat_priv;
        if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
            if (((*(plat_priv)).pwr_ctrl_mode) == ((((1 as i32)) as u32))) {
                ret = cnss_power_on_device(plat_priv, ((0 as i32)) != 0);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_resume_early\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to power on device, err = %d\n\0".as_ptr()) as *mut u8), ret);
                }
            }
            break '__lbl_out;
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5207
unsafe extern "C" fn cnss_pci_suspend_noirq(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        pci_dev = to_pci_dev(((dev) as *const device));
        pci_priv = cnss_get_pci_priv(pci_dev);
        if (!(!(pci_priv).is_null())) {
            break '__lbl_out;
        }
        if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
            break '__lbl_out;
        }
        driver_ops = (*(pci_priv)).driver_ops;
        plat_priv = (*(pci_priv)).plat_priv;
        if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (!(driver_ops).is_null()))) && (((*(driver_ops)).suspend_noirq).is_some())) {
            ret = (((*(driver_ops)).suspend_noirq).unwrap_unchecked())(pci_dev);
        }
        if ((((((((*(pci_priv)).disable_pc) as i32)) != 0) && ((!((pci_dev::__bf_get_state_saved(((pci_dev) as *const pci_dev))) != 0))))) && ((!(((*((*(pci_priv)).plat_priv)).use_pm_domain) != 0)))) {
            pci_save_state(pci_dev);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5236
unsafe extern "C" fn cnss_pci_resume_noirq(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        pci_dev = to_pci_dev(((dev) as *const device));
        pci_priv = cnss_get_pci_priv(pci_dev);
        if (!(!(pci_priv).is_null())) {
            break '__lbl_out;
        }
        if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
            break '__lbl_out;
        }
        plat_priv = (*(pci_priv)).plat_priv;
        driver_ops = (*(pci_priv)).driver_ops;
        if ((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((26 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (!(driver_ops).is_null()))) && (((*(driver_ops)).resume_noirq).is_some()))) && ((!(((*(pci_priv)).pci_link_down_ind) != 0)))) {
            ret = (((*(driver_ops)).resume_noirq).unwrap_unchecked())(pci_dev);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 5261
unsafe extern "C" fn cnss_pci_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    if (!(!(pci_priv).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((11 as i32)).wrapping_neg();
    }
    if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
        return ((11 as i32)).wrapping_neg();
    }
    if ((*(pci_priv)).pci_link_down_ind) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link down recovery is in progress!\n\0".as_ptr()) as *mut u8));
        return ((11 as i32)).wrapping_neg();
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((((*(pci_priv)).drv_supported) as i32)) != 0)) {
        (*(pci_priv)).drv_connected_last = ((cnss_pci_get_drv_connected(((pci_priv) as *mut core::ffi::c_void))) as u8);
        if (!(((*(pci_priv)).drv_connected_last) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Firmware does not support non-DRV suspend, reject\n\0".as_ptr()) as *mut u8));
            return ((11 as i32)).wrapping_neg();
        }
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime suspend start\n\0".as_ptr()) as *mut u8));
    driver_ops = (*(pci_priv)).driver_ops;
    if ((((!(driver_ops).is_null()) && (!((*(driver_ops)).runtime_ops).is_null()))) && (((*((*(driver_ops)).runtime_ops)).runtime_suspend).is_some())) {
        ret = (((*((*(driver_ops)).runtime_ops)).runtime_suspend).unwrap_unchecked())(pci_dev);
        if ((((((((*(plat_priv)).rc_pm_control) as i32)) != 0) && ((!((ret) != 0))))) && ((!((cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0)))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Auto suspend fail change status to EAGAIN\n\0".as_ptr()) as *mut u8));
            ret = ((11 as i32)).wrapping_neg();
        }
    } else {
        ret = cnss_auto_suspend(dev);
    }
    if (ret) != 0 {
        (*(pci_priv)).drv_connected_last = (0 as u8);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_suspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime suspend status: %d\n\0".as_ptr()) as *mut u8), ret);
    return ret;
}

// source line 5317
unsafe extern "C" fn cnss_pci_runtime_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut driver_ops: *mut cnss_wlan_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_wlan_driver);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_out: {
        ret = (0 as i32);
        pci_dev = to_pci_dev(((dev) as *const device));
        pci_priv = cnss_get_pci_priv(pci_dev);
        if (!(!(pci_priv).is_null())) {
            return ((11 as i32)).wrapping_neg();
        }
        plat_priv = (*(pci_priv)).plat_priv;
        if (!(!(plat_priv).is_null())) {
            return ((11 as i32)).wrapping_neg();
        }
        if (!(cnss_is_device_powered_on((*(pci_priv)).plat_priv))) {
            return ((11 as i32)).wrapping_neg();
        }
        if ((*(pci_priv)).pci_link_down_ind) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI link down recovery is in progress!\n\0".as_ptr()) as *mut u8));
            return ((11 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime resume start\n\0".as_ptr()) as *mut u8));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Internal resume trigger\n\0".as_ptr()) as *mut u8));
            ret = cnss_auto_resume(dev);
            break '__lbl_out;
        }
        driver_ops = (*(pci_priv)).driver_ops;
        if ((((!(driver_ops).is_null()) && (!((*(driver_ops)).runtime_ops).is_null()))) && (((*((*(driver_ops)).runtime_ops)).runtime_resume).is_some())) {
            ret = (((*((*(driver_ops)).runtime_ops)).runtime_resume).unwrap_unchecked())(pci_dev);
            if (((!((ret) != 0))) && ((cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0)) {
                cnss_auto_resume(dev);
            }
        } else {
            ret = cnss_auto_resume(dev);
        }
    } // label: out
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime resume status: %d\n\0".as_ptr()) as *mut u8), ret);
    return ret;
    0 as i32
}

// source line 5374
unsafe extern "C" fn cnss_pci_runtime_idle(mut dev: *mut device) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_runtime_idle\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime idle\n\0".as_ptr()) as *mut u8));
    pm_request_autosuspend(dev);
    return ((16 as i32)).wrapping_neg();
}

// source line 5383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_wlan_pm_control(mut dev: *mut device, mut vote: bool) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if cnss_pci_get_drv_supported(pci_priv) {
        ret = cnss_pci_disable_pc(pci_priv, vote);
        if (ret) != 0 {
            return ret;
        }
    }
    (*(pci_priv)).disable_pc = ((vote) as u8);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_wlan_pm_control\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s PCIe power collapse\n\0".as_ptr()) as *mut u8), (if (((vote) as i32)) != 0 { ((b"disable\0".as_ptr()) as *mut u8) } else { ((b"enable\0".as_ptr()) as *mut u8) }));
    return (0 as i32);
}

// source line 5406
unsafe extern "C" fn cnss_pci_pm_runtime_get_record(mut pci_priv: *mut cnss_pci_data, mut id: u32) {
    if ((id) >= ((((2 as i32)) as u32))) {
        return;
    }
    atomic_inc((((&raw mut ((*(pci_priv)).pm_stats).runtime_get)) as *mut atomic_t));
    atomic_inc((((((((&raw mut ((*(pci_priv)).pm_stats).runtime_get_id)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    (*((((&raw mut ((*(pci_priv)).pm_stats).runtime_get_timestamp_id)) as *mut u64)).wrapping_offset((id) as isize)) = cnss_get_host_timestamp((*(pci_priv)).plat_priv);
}

// source line 5418
unsafe extern "C" fn cnss_pci_pm_runtime_put_record(mut pci_priv: *mut cnss_pci_data, mut id: u32) {
    if ((id) >= ((((2 as i32)) as u32))) {
        return;
    }
    atomic_inc((((&raw mut ((*(pci_priv)).pm_stats).runtime_put)) as *mut atomic_t));
    atomic_inc((((((((&raw mut ((*(pci_priv)).pm_stats).runtime_put_id)) as *mut atomic_t)).wrapping_offset((id) as isize))) as *mut atomic_t));
    (*((((&raw mut ((*(pci_priv)).pm_stats).runtime_put_timestamp_id)) as *mut u64)).wrapping_offset((id) as isize)) = cnss_get_host_timestamp((*(pci_priv)).plat_priv);
}

// source line 5430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_show_usage_count(mut pci_priv: *mut cnss_pci_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_show_usage_count\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime PM usage count: %d\n\0".as_ptr()) as *mut u8), atomic_read((((((&raw mut ((*(dev)).power).usage_count)) as *mut atomic_t)) as *const atomic_t)));
}

// source line 5443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_request_resume(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut status: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    status = ((*(dev)).power).runtime_status;
    if ((((status) == ((3 as i32)))) || (((status) == ((2 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_request_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime PM resume is requested by %ps\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
    }
    return pm_request_resume(dev);
}

// source line 5461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_resume(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut status: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    status = ((*(dev)).power).runtime_status;
    if ((((status) == ((3 as i32)))) || (((status) == ((2 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_resume\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime PM resume is requested by %ps\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
    }
    return pm_runtime_resume(dev);
}

// source line 5479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_get(mut pci_priv: *mut cnss_pci_data, mut id: u32) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut status: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    status = ((*(dev)).power).runtime_status;
    if ((((status) == ((3 as i32)))) || (((status) == ((2 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_get\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime PM resume is requested by %ps\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
    }
    cnss_pci_pm_runtime_get_record(pci_priv, id);
    return pm_runtime_get(dev);
}

// source line 5500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_get_sync(mut pci_priv: *mut cnss_pci_data, mut id: u32) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut status: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    status = ((*(dev)).power).runtime_status;
    if ((((status) == ((3 as i32)))) || (((status) == ((2 as i32))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_get_sync\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Runtime PM resume is requested by %ps\n\0".as_ptr()) as *mut u8), ((((core::ptr::null_mut::<core::ffi::c_void>()) as u64)) as *mut core::ffi::c_void));
    }
    cnss_pci_pm_runtime_get_record(pci_priv, id);
    return pm_runtime_get_sync(dev);
}

// source line 5521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_get_noresume(mut pci_priv: *mut cnss_pci_data, mut id: u32) {
    if (!(!(pci_priv).is_null())) {
        return;
    }
    cnss_pci_pm_runtime_get_record(pci_priv, id);
    pm_runtime_get_noresume((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
}

// source line 5531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_put_autosuspend(mut pci_priv: *mut cnss_pci_data, mut id: u32) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    if ((atomic_read((((((&raw mut ((*(dev)).power).usage_count)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_put_autosuspend\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore excessive runtime PM put operation\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_pci_pm_runtime_put_record(pci_priv, id);
    return pm_runtime_put_autosuspend((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
}

// source line 5551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_put_noidle(mut pci_priv: *mut cnss_pci_data, mut id: u32) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    if ((atomic_read((((((&raw mut ((*(dev)).power).usage_count)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_pm_runtime_put_noidle\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore excessive runtime PM put operation\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_pci_pm_runtime_put_record(pci_priv, id);
    pm_runtime_put_noidle((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
}

// source line 5570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_pm_runtime_mark_last_busy(mut pci_priv: *mut cnss_pci_data) {
    if (!(!(pci_priv).is_null())) {
        return;
    }
    pm_runtime_mark_last_busy((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
}

// source line 5578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_auto_suspend(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    if (!(((*(pci_priv)).qmi_send_usage_count) != 0)) {
        ret = cnss_pci_suspend_bus(pci_priv);
        if (ret) != 0 {
            mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
            return ret;
        }
    }
    cnss_pci_set_auto_suspended(((pci_priv) as *mut core::ffi::c_void), (1 as i32));
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    cnss_pci_set_monitor_wake_intr(((pci_priv) as *mut core::ffi::c_void), ((1 as i32)) != 0);
    cnss_setup_bus_bandwidth(plat_priv, (0 as u32), ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 5615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_auto_resume(mut dev: *mut device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    ret = cnss_pci_resume_bus(pci_priv);
    if (ret) != 0 {
        mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
        return ret;
    }
    cnss_pci_set_auto_suspended(((pci_priv) as *mut core::ffi::c_void), (0 as i32));
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    cnss_request_bus_bandwidth(dev, ((*(plat_priv)).icc).current_bw_vote);
    (*(pci_priv)).drv_connected_last = (0 as u8);
    return (0 as i32);
}

// source line 5646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_force_wake_request_sync(mut dev: *mut device, mut timeout_us: i32) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut mhi_ctrl: *mut mhi_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_controller);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    mhi_ctrl = (*(pci_priv)).mhi_ctrl;
    if (!(!(mhi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    if (timeout_us) != 0 {
        return cnss_mhi_device_get_sync_atomic(pci_priv, timeout_us, ((0 as i32)) != 0);
    } else {
        return mhi_device_get_sync((*(mhi_ctrl)).mhi_dev);
    }
    0 as i32
}

// source line 5692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_force_wake_request(mut dev: *mut device) -> i32 {
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_wake_request\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"cnss_pci_force_wake_request: Obsolete API as no-op\0".as_ptr()) as *mut u8));
    return (0 as i32);
}

// source line 5700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_is_device_awake(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut mhi_ctrl: *mut mhi_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_controller);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    mhi_ctrl = (*(pci_priv)).mhi_ctrl;
    if (!(!(mhi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (((((*(mhi_ctrl)).dev_state) == ((((2 as i32)) as u32)))) as i32);
}

// source line 5730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_force_wake_release(mut dev: *mut device) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut mhi_ctrl: *mut mhi_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_controller);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    match (((*(pci_priv)).device_id) as i128) {
        4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    mhi_ctrl = (*(pci_priv)).mhi_ctrl;
    if (!(!(mhi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    mhi_device_put((*(mhi_ctrl)).mhi_dev);
    return (0 as i32);
}

// source line 5770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_qmi_send_get(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (*(plat_priv)).rc_pm_control {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_qmi_send_get\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI stats not supported in rc_pm_ctrl\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    if (((cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0) && ((!(((*(pci_priv)).qmi_send_usage_count) != 0)))) {
        ret = cnss_pci_resume_bus(pci_priv);
    }
    { let __lp = ((&raw mut (*(pci_priv)).qmi_send_usage_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_qmi_send_get\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Increased QMI send usage count to %d\n\0".as_ptr()) as *mut u8), (*(pci_priv)).qmi_send_usage_count);
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    return ret;
}

// source line 5799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_qmi_send_put(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (*(plat_priv)).rc_pm_control {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_qmi_send_put\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"QMI stats not supported in rc_pm_ctrl\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    if ((*(pci_priv)).qmi_send_usage_count) != 0 {
        { let __lp = ((&raw mut (*(pci_priv)).qmi_send_usage_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_qmi_send_put\0".as_ptr()) as *const u8), (((8 as i32)) as u32), (((7 as i32)) as u32), ((b"Decreased QMI send usage count to %d\n\0".as_ptr()) as *mut u8), (*(pci_priv)).qmi_send_usage_count);
    if (((((cnss_pci_get_auto_suspended(((pci_priv) as *mut core::ffi::c_void))) != 0) && ((!(((*(pci_priv)).qmi_send_usage_count) != 0))))) && ((!((cnss_pcie_is_device_down(pci_priv)) != 0)))) {
        ret = cnss_pci_suspend_bus(pci_priv);
    }
    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
    return ret;
}

// source line 5830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_send_buffer_to_afcmem(mut dev: *mut device, mut afcdb: *const u8, mut len: u32, mut slotid: u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut status: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_err: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (!(!(plat_priv).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
        if ((((slotid) as i32)) >= ((2 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_buffer_to_afcmem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid slot id %d\n\0".as_ptr()) as *mut u8), ((slotid) as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((len) > ((((4096 as i32)) as u32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_buffer_to_afcmem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"len %d greater than slot size\0".as_ptr()) as *mut u8), len);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
                if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((10 as i32)) as u32))) {
                    mem = ((*(fw_mem).wrapping_offset((i) as isize))).va;
                    status = (((((mem) as *mut u8).wrapping_offset((((((slotid) as i32)).wrapping_mul((4096 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u32);
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(mem).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_send_buffer_to_afcmem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"AFC mem is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memcpy((((mem) as *mut u8).wrapping_offset((((((slotid) as i32)).wrapping_mul((4096 as i32)))) as isize) as *mut core::ffi::c_void), ((afcdb) as *const core::ffi::c_void), ((len) as u64));
        if ((len) < ((((4096 as i32)) as u32))) {
            memset(((((((mem) as *mut u8).wrapping_offset((((((slotid) as i32)).wrapping_mul((4096 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((len) as isize) as *mut core::ffi::c_void), (0 as i32), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64));
        }
        (*(status).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
        return (0 as i32);
    } // label: err
    return ret;
    0 as i32
}

// source line 5880
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_reset_afcmem(mut dev: *mut device, mut slotid: u8) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        plat_priv = cnss_bus_dev_to_plat_priv(dev);
        mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (!(!(plat_priv).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
        if ((((slotid) as i32)) >= ((2 as i32))) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_reset_afcmem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid slot id %d\n\0".as_ptr()) as *mut u8), ((slotid) as i32));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
                if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((10 as i32)) as u32))) {
                    mem = ((*(fw_mem).wrapping_offset((i) as isize))).va;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(mem).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_reset_afcmem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"AFC mem is not available\n\0".as_ptr()) as *mut u8));
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        memset((((mem) as *mut u8).wrapping_offset((((((slotid) as i32)).wrapping_mul((4096 as i32)))) as isize) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
        return (0 as i32);
    } // label: err
    return ret;
    0 as i32
}

// source line 5918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_alloc_fw_mem(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut i: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                plat_priv = (*(pci_priv)).plat_priv;
                fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
                dev = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len)))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (!((((!(!(((*(fw_mem).wrapping_offset((i) as isize))).va).is_null()))) && ((((*(fw_mem).wrapping_offset((i) as isize))).size) != 0)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: retry
            2 => {
                ((*(fw_mem).wrapping_offset((i) as isize))).va = dma_alloc_attrs(dev, ((*(fw_mem).wrapping_offset((i) as isize))).size, (((&raw mut ((*(fw_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), (3264 as u32), ((*(fw_mem).wrapping_offset((i) as isize))).attrs);
                if (!(!(((*(fw_mem).wrapping_offset((i) as isize))).va).is_null())) {
                    if (((((*(fw_mem).wrapping_offset((i) as isize))).attrs) & ((64 as u64)))) != 0 {
                        { let __lp = ((&raw mut ((*(fw_mem).wrapping_offset((i) as isize))).attrs)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((64 as u64))))); *__lp = __nv; __nv };
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_alloc_fw_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Fallback to non-contiguous memory for FW, Mem type: %u\n\0".as_ptr()) as *mut u8), ((*(fw_mem).wrapping_offset((i) as isize))).r#type);
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_alloc_fw_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for FW, size: 0x%zx, type: %u\n\0".as_ptr()) as *mut u8), ((*(fw_mem).wrapping_offset((i) as isize))).size, ((*(fw_mem).wrapping_offset((i) as isize))).r#type);
                    {
                        {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_alloc_fw_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ASSERT at line %d\n\0".as_ptr()) as *mut u8), (5945 as i32));
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_cnss2_pci_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5954
unsafe extern "C" fn cnss_pci_free_fw_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut fw_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
    let mut dev: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_1; }
            if ((!(((*(fw_mem).wrapping_offset((i) as isize))).va).is_null()) && ((((*(fw_mem).wrapping_offset((i) as isize))).size) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_fw_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Freeing memory for FW, va: 0x%pK, pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *mut u8), ((*(fw_mem).wrapping_offset((i) as isize))).va, (((&raw mut ((*(fw_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(fw_mem).wrapping_offset((i) as isize))).size, ((*(fw_mem).wrapping_offset((i) as isize))).r#type);
                dma_free_attrs(dev, ((*(fw_mem).wrapping_offset((i) as isize))).size, ((*(fw_mem).wrapping_offset((i) as isize))).va, ((*(fw_mem).wrapping_offset((i) as isize))).pa, ((*(fw_mem).wrapping_offset((i) as isize))).attrs);
                ((*(fw_mem).wrapping_offset((i) as isize))).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                ((*(fw_mem).wrapping_offset((i) as isize))).pa = (0 as u64);
                ((*(fw_mem).wrapping_offset((i) as isize))).size = (0 as u64);
                ((*(fw_mem).wrapping_offset((i) as isize))).r#type = (0 as u32);
            }
        }
    }
    (*(plat_priv)).fw_mem_seg_len = (0 as u32);
}

// source line 5979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_alloc_qdss_mem(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut qdss_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            if (((!(!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null()))) && ((((*(qdss_mem).wrapping_offset((i) as isize))).size) != 0)) {
                ((*(qdss_mem).wrapping_offset((i) as isize))).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), ((*(qdss_mem).wrapping_offset((i) as isize))).size, (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), (3264 as u32));
                if (!(!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_alloc_qdss_mem\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate QDSS memory for FW, size: 0x%zx, type: %u, chuck-ID: %d\n\0".as_ptr()) as *mut u8), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type, i);
                    break '__kf_loop_1;
                }
            }
        }
    }
    if ((((i) as u32)) < ((*(plat_priv)).qdss_mem_seg_len)) {
        {
            j = i;
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < ((*(plat_priv)).qdss_mem_seg_len))) { break '__kf_loop_2; }
                ((*(qdss_mem).wrapping_offset((j) as isize))).r#type = (0 as u32);
                ((*(qdss_mem).wrapping_offset((j) as isize))).size = (0 as u64);
            }
        }
        (*(plat_priv)).qdss_mem_seg_len = ((i) as u32);
    }
    return (0 as i32);
}

// source line 6013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_free_qdss_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut qdss_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).qdss_mem)) as *mut cnss_fw_mem);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            if ((!(((*(qdss_mem).wrapping_offset((i) as isize))).va).is_null()) && ((((*(qdss_mem).wrapping_offset((i) as isize))).size) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_qdss_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Freeing memory for QDSS: pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *mut u8), (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type);
                dma_free_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).va, ((*(qdss_mem).wrapping_offset((i) as isize))).pa);
                ((*(qdss_mem).wrapping_offset((i) as isize))).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                ((*(qdss_mem).wrapping_offset((i) as isize))).pa = (0 as u64);
                ((*(qdss_mem).wrapping_offset((i) as isize))).size = (0 as u64);
                ((*(qdss_mem).wrapping_offset((i) as isize))).r#type = (0 as u32);
            }
        }
    }
    (*(plat_priv)).qdss_mem_seg_len = (0 as u32);
}

// source line 6036
unsafe extern "C" fn __cnss_pci_add_fw_prefix_name(mut pci_priv: *mut cnss_pci_data, mut prefix_name: *mut u8, mut name: *mut u8) {
    match (((*(pci_priv)).device_id) as i128) {
        4354 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"qcn7605/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4353 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"qca6390/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4355 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"qca6490/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4359 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"kiwi/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4362 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"mango/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4366 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"peach/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4370 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"wcn7760/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        4369 => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"fig/%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scnprintf(prefix_name, (((40 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), name);
            break '__kf_sw_1;
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"__cnss_pci_add_fw_prefix_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW name added with prefix: %s\n\0".as_ptr()) as *mut u8), prefix_name);
}

// source line 6080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_add_fw_prefix_name(mut pci_priv: *mut cnss_pci_data, mut prefix_name: *mut u8, mut name: *mut u8) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(((*(plat_priv)).use_fw_path_with_prefix) != 0)) {
        scnprintf(prefix_name, (((40 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), name);
        return;
    }
    __cnss_pci_add_fw_prefix_name(pci_priv, prefix_name, name);
}

// source line 6098
unsafe extern "C" fn cnss_pci_add_fw_infix_name(mut pci_priv: *mut cnss_pci_data, mut input_name: *mut u8, mut output_name: *mut u8) {
    let mut device_name: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut empty_char: *mut u8 = ((b"\x00\0".as_ptr()) as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    __cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (device_name))) as *mut u8), empty_char);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((0 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((47 as i32))) {
                (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
    }
    (*((((&raw mut (device_name))) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
    scnprintf(output_name, (((40 as i32)) as u64), ((input_name) as *const u8), (((&raw mut (device_name))) as *mut u8));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_add_fw_infix_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW infix output filename %s\n\0".as_ptr()) as *mut u8), output_name);
}

// source line 6122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_load_sku_license(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut sku_license_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).sku_license_mem)) as *mut cnss_fw_mem);
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut soft_sku_filename: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((*(pci_priv)).device_id) != ((((4369 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_sku_license\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Soft SKU not supported for device ID: (0x%x)\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
        return (0 as i32);
    }
    soft_sku_filename = ((b"cnss_softsku_%s.pfm\0".as_ptr()) as *mut u8);
    if (((!(!((*(sku_license_mem)).va).is_null()))) && ((!(((*(sku_license_mem)).size) != 0)))) {
        cnss_pci_add_fw_infix_name(pci_priv, soft_sku_filename, (((&raw mut (filename))) as *mut u8));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_sku_license\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
        ret = cnss_request_firmware_update_timer(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_sku_license\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load Soft SKU License: %s, ret: %d\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), ret);
            return ret;
        }
        (*(sku_license_mem)).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(sku_license_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(sku_license_mem)).va).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_sku_license\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for SKU License, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(sku_license_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(sku_license_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 6170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_load_tme_patch(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut tme_lite_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).tme_lite_mem)) as *mut cnss_fw_mem);
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut tme_patch_filename: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((*(pci_priv)).device_id) != ((((4369 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_patch\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TME-L not supported for device ID: (0x%x)\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
        return (0 as i32);
    }
    match ((((*(plat_priv)).device_version).major_version) as i128) {
        1 => '__kf_sw_1: {
            tme_patch_filename = ((b"tmel_%s_10.elf\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            tme_patch_filename = ((b"tmel_%s_20.elf\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_patch\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invalid device major version(0x%x)\n\0".as_ptr()) as *mut u8), ((*(plat_priv)).device_version).major_version);
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (((!(!((*(tme_lite_mem)).va).is_null()))) && ((!(((*(tme_lite_mem)).size) != 0)))) {
        cnss_pci_add_fw_infix_name(pci_priv, tme_patch_filename, (((&raw mut (filename))) as *mut u8));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_patch\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
        ret = cnss_request_firmware_update_timer(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_patch\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load TME-L patch: %s, ret: %d\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), ret);
            return ret;
        }
        (*(tme_lite_mem)).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(tme_lite_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(tme_lite_mem)).va).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_patch\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for TME Lite Patch, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(tme_lite_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(tme_lite_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 6230
unsafe extern "C" fn cnss_pci_free_tme_lite_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut tme_lite_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).tme_lite_mem)) as *mut cnss_fw_mem);
    if ((!((*(tme_lite_mem)).va).is_null()) && (((*(tme_lite_mem)).size) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_tme_lite_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Freeing memory for TME patch, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(tme_lite_mem)).va, (((&raw mut (*(tme_lite_mem)).pa)) as *mut u64), (*(tme_lite_mem)).size);
        dma_free_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(tme_lite_mem)).size, (*(tme_lite_mem)).va, (*(tme_lite_mem)).pa);
    }
    (*(tme_lite_mem)).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(tme_lite_mem)).pa = (0 as u64);
    (*(tme_lite_mem)).size = (0 as u64);
}

// source line 6247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_load_tme_opt_file(mut pci_priv: *mut cnss_pci_data, mut file: i32) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut tme_lite_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut tme_opt_filename: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tme_opt_filename_outcome: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((*(pci_priv)).device_id) != ((((4369 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_opt_file\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"TME-L not supported for device ID: (0x%x)\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
        return (0 as i32);
    }
    if ((file) == ((1 as i32))) {
        tme_opt_filename = ((b"%s_sec.dat\0".as_ptr()) as *mut u8);
        tme_lite_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((0 as i32)) as isize))) as *mut cnss_fw_mem);
    } else {
        if ((file) == ((2 as i32))) {
            tme_opt_filename = ((b"%s_rpr.bin\0".as_ptr()) as *mut u8);
            tme_lite_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((1 as i32)) as isize))) as *mut cnss_fw_mem);
        } else {
            if ((file) == ((3 as i32))) {
                tme_opt_filename = ((b"%s_dpr.bin\0".as_ptr()) as *mut u8);
                tme_lite_mem = (((((((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem)).wrapping_offset(((2 as i32)) as isize))) as *mut cnss_fw_mem);
            }
        }
    }
    if (!(!(tme_lite_mem).is_null())) {
        return (0 as i32);
    }
    if (((!(!((*(tme_lite_mem)).va).is_null()))) && ((!(((*(tme_lite_mem)).size) != 0)))) {
        cnss_pci_add_fw_infix_name(pci_priv, tme_opt_filename, (((&raw mut (tme_opt_filename_outcome))) as *mut u8));
        cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (filename))) as *mut u8), (((&raw mut (tme_opt_filename_outcome))) as *mut u8));
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_opt_file\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
        ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8), (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_opt_file\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load TME-L opt file: %s, ret: %d\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), ret);
            return ret;
        }
        (*(tme_lite_mem)).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(tme_lite_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(tme_lite_mem)).va).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_tme_opt_file\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for TME-L opt file %s,size: 0x%zx\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), (*(fw_entry)).size);
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(tme_lite_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(tme_lite_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 6312
unsafe extern "C" fn cnss_pci_free_tme_opt_file_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut tme_opt_file_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).tme_opt_file_mem)) as *mut cnss_fw_mem);
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((!(((*(tme_opt_file_mem).wrapping_offset((i) as isize))).va).is_null()) && ((((*(tme_opt_file_mem).wrapping_offset((i) as isize))).size) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_tme_opt_file_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Free memory for TME opt file,va:0x%pK, pa:%pa, size:0x%zx\n\0".as_ptr()) as *mut u8), ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).va, (((&raw mut ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).size);
                dma_free_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).size, ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).va, ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).pa);
            }
            ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).pa = (0 as u64);
            ((*(tme_opt_file_mem).wrapping_offset((i) as isize))).size = (0 as u64);
        }
    }
}

// source line 6342
unsafe extern "C" fn cnss_bdf_map_parse_section(mut line: *const u8, mut sec_vid: *mut u16, mut sec_did: *mut u16) -> i32 {
    let mut v: u32 = 0 as u32;
    let mut d: u32 = 0 as u32;
    if (((((*(line))) as i32)) != ((91 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((sscanf(line, ((b"[pcie_dev_%4x_%4x]\0".as_ptr()) as *const u8), (((&raw mut (v))) as *mut u32), (((&raw mut (d))) as *mut u32))) != ((2 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sec_vid)) = ((v) as u16);
    (*(sec_did)) = ((d) as u16);
    return (0 as i32);
}

// source line 6367
unsafe extern "C" fn cnss_bdf_map_parse_entry(mut line: *const u8, mut ssid: *mut u16, mut svid: *mut u16, mut board_id: *mut u32) -> i32 {
    let mut subsys: u32 = 0 as u32;
    let mut bid: i32 = (0 as i32);
    let mut key_start: i32 = (0 as i32);
    let mut key_end: i32 = (0 as i32);
    let mut val_start: i32 = (0 as i32);
    '__kf_loop_1: while (((((((*(line))) as i32)) == ((32 as i32)))) || ((((((*(line))) as i32)) == ((9 as i32))))) {
        { let __old = line; let __nv = (__old).wrapping_offset(1); line = __nv; __old };
    }
    if (((((((((*(line))) as i32)) == ((0 as i32)))) || ((((((*(line))) as i32)) == ((10 as i32)))))) || ((((((*(line))) as i32)) == ((35 as i32))))) {
        return ((11 as i32)).wrapping_neg();
    }
    if (((((*(line))) as i32)) == ((91 as i32))) {
        return ((11 as i32)).wrapping_neg();
    }
    if ((((sscanf(line, ((b"SUBSYS_%n%8x%n =%n\0".as_ptr()) as *const u8), (((&raw mut (key_start))) as *mut i32), (((&raw mut (subsys))) as *mut u32), (((&raw mut (key_end))) as *mut i32), (((&raw mut (val_start))) as *mut i32))) != ((1 as i32)))) || (((val_start) == ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((key_end).wrapping_sub(key_start))) != ((8 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((sscanf((line).wrapping_offset((val_start) as isize), ((b" %i\0".as_ptr()) as *const u8), (((&raw mut (bid))) as *mut i32))) != ((1 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(ssid)) = ((((subsys) >> (((16 as i32)) as u32))) as u16);
    (*(svid)) = ((((subsys) & ((((65535 as i32)) as u32)))) as u16);
    (*(board_id)) = ((bid) as u32);
    return (0 as i32);
}

// source line 6421
unsafe extern "C" fn cnss_pcie_parse_bdf_ini(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut buf: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut buf_end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut line_start: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut line_end: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut line: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut q_vid: u16 = 0 as u16;
    let mut q_did: u16 = 0 as u16;
    let mut q_ssid: u16 = 0 as u16;
    let mut q_svid: u16 = 0 as u16;
    let mut sec_vid: u16 = (0 as u16);
    let mut sec_did: u16 = (0 as u16);
    let mut e_ssid: u16 = 0 as u16;
    let mut e_svid: u16 = 0 as u16;
    let mut board_id: u32 = 0 as u32;
    let mut in_valid_section: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut found: i32 = (0 as i32);
    q_vid = (*(pci_priv)).pci_vendor_id;
    q_did = (((*(pci_priv)).device_id) as u16);
    q_ssid = (*(pci_priv)).pci_subsystem_device;
    q_svid = (*(pci_priv)).pci_subsystem_vendor;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_parse_bdf_ini\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BDF INI lookup: VID=0x%04x DID=0x%04x SSID=0x%04x SVID=0x%04x\n\0".as_ptr()) as *mut u8), ((q_vid) as i32), ((q_did) as i32), ((q_ssid) as i32), ((q_svid) as i32));
    ret = cnss_request_firmware_direct(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), ((b"wlan_pci_subsys_bdf_map.ini\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_parse_bdf_ini\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"BDF INI %s not found: %d\n\0".as_ptr()) as *mut u8), ((b"wlan_pci_subsys_bdf_map.ini\0".as_ptr()) as *mut u8), ret);
        return ((2 as i32)).wrapping_neg();
    }
    buf = (*(fw_entry)).data;
    buf_end = (buf).wrapping_offset(((*(fw_entry)).size) as isize);
    line_start = buf;
    '__kf_loop_1: while ((line_start) < (buf_end)) {
        line_end = ((memchr(((line_start) as *const core::ffi::c_void), (10 as i32), ((((((((buf_end) as usize as isize).wrapping_sub((line_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))) as *const u8);
        if (!(!(line_end).is_null())) {
            line_end = buf_end;
        }
        len = { let mut __UNIQUE_ID_x__787: i32 = ((((((((line_end) as usize as isize).wrapping_sub((line_start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
let mut __UNIQUE_ID_y__788: i32 = (127 as i32);
(if ((__UNIQUE_ID_x__787) < (__UNIQUE_ID_y__788)) { __UNIQUE_ID_x__787 } else { __UNIQUE_ID_y__788 }) };
        memcpy((((((&raw mut (line))) as *mut u8)) as *mut core::ffi::c_void), ((line_start) as *const core::ffi::c_void), ((len) as u64));
        (*((((&raw mut (line))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        line_start = (line_end).wrapping_offset(((1 as i32)) as isize);
        if (((((*((((&raw mut (line))) as *mut u8)))) as i32)) == ((91 as i32))) {
            if (!((cnss_bdf_map_parse_section((((((&raw mut (line))) as *mut u8)) as *const u8), (((&raw mut (sec_vid))) as *mut u16), (((&raw mut (sec_did))) as *mut u16))) != 0)) {
                in_valid_section = ((1 as i32)) != 0;
            } else {
                in_valid_section = ((0 as i32)) != 0;
                sec_vid = (0 as u16);
                sec_did = (0 as u16);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_parse_bdf_ini\0".as_ptr()) as *const u8), (((4 as i32)) as u32), (((4 as i32)) as u32), ((b"BDF INI malformed section: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (line))) as *mut u8));
            }
            continue '__kf_loop_1;
        }
        if (!(in_valid_section)) {
            continue '__kf_loop_1;
        }
        ret = cnss_bdf_map_parse_entry((((((&raw mut (line))) as *mut u8)) as *const u8), (((&raw mut (e_ssid))) as *mut u16), (((&raw mut (e_svid))) as *mut u16), (((&raw mut (board_id))) as *mut u32));
        if ((ret) == (((11 as i32)).wrapping_neg())) {
            continue '__kf_loop_1;
        }
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_parse_bdf_ini\0".as_ptr()) as *const u8), (((4 as i32)) as u32), (((4 as i32)) as u32), ((b"BDF INI malformed entry: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (line))) as *mut u8));
            continue '__kf_loop_1;
        }
        if ((((((((((sec_vid) as i32)) == (((q_vid) as i32)))) && (((((sec_did) as i32)) == (((q_did) as i32)))))) && (((((e_ssid) as i32)) == (((q_ssid) as i32)))))) && (((((e_svid) as i32)) == (((q_svid) as i32))))) {
            found = (1 as i32);
            break '__kf_loop_1;
        }
    }
    release_firmware(fw_entry);
    if (!((found) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pcie_parse_bdf_ini\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"BDF INI: SUBSYS_%04X%04X -> board_id=0x%x\n\0".as_ptr()) as *mut u8), ((q_ssid) as i32), ((q_svid) as i32), board_id);
    (*(pci_priv)).pcie_board_id = board_id;
    (*(pci_priv)).pcie_board_id_valid = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 6511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_lookup_board_id(mut pci_priv: *mut cnss_pci_data, mut board_id: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (*(pci_priv)).pcie_board_id_valid {
        (*(board_id)) = (*(pci_priv)).pcie_board_id;
        return (0 as i32);
    }
    ret = cnss_pcie_parse_bdf_ini(pci_priv);
    if (ret) != 0 {
        return ret;
    }
    (*(board_id)) = (*(pci_priv)).pcie_board_id;
    return (0 as i32);
}

// source line 6528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_load_m3(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut m3_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).m3_mem)) as *mut cnss_fw_mem);
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut phy_filename: *mut u8 = ((b"phy_ucode.elf\0".as_ptr()) as *mut u8);
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    match (((*(pci_priv)).device_id) as i128) {
        62 => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_m3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid device ID (0x%x) to load phy image\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
            return ((22 as i32)).wrapping_neg();
        },
        4352 | 4353 | 4355 => '__kf_sw_1: {
            phy_filename = ((b"m3.bin\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            match ((((*(plat_priv)).device_version).major_version) as i128) {
                2 => '__kf_sw_2: {
                    phy_filename = ((b"phy_ucode20.elf\0".as_ptr()) as *mut u8);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((!(!((*(m3_mem)).va).is_null()))) && ((!(((*(m3_mem)).size) != 0)))) {
        cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (filename))) as *mut u8), phy_filename);
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_m3\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
        ret = cnss_request_firmware_update_timer(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_m3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load M3 image: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
            return ret;
        }
        (*(m3_mem)).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(m3_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(m3_mem)).va).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_m3\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for M3, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(m3_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(m3_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 6599
unsafe extern "C" fn cnss_pci_free_m3_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut m3_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).m3_mem)) as *mut cnss_fw_mem);
    if ((!((*(m3_mem)).va).is_null()) && (((*(m3_mem)).size) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_m3_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Freeing memory for M3, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(m3_mem)).va, (((&raw mut (*(m3_mem)).pa)) as *mut u64), (*(m3_mem)).size);
        dma_free_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(m3_mem)).size, (*(m3_mem)).va, (*(m3_mem)).pa);
    }
    (*(m3_mem)).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(m3_mem)).pa = (0 as u64);
    (*(m3_mem)).size = (0 as u64);
}

// source line 6622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_free_blob_mem(mut pci_priv: *mut cnss_pci_data) {
}

// source line 6627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_load_aux(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut aux_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).aux_mem)) as *mut cnss_fw_mem);
    let mut filename: [u8; 40] = core::mem::zeroed::<[u8; 40]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(aux_mem)).va).is_null()))) && ((!(((*(aux_mem)).size) != 0)))) {
        if ((((*(plat_priv)).device_version).major_version) == ((((2 as i32)) as u32))) {
            cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (filename))) as *mut u8), ((b"aux_ucode20.elf\0".as_ptr()) as *mut u8));
        } else {
            cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (filename))) as *mut u8), ((b"aux_ucode.elf\0".as_ptr()) as *mut u8));
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_aux\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invoke firmware_request_nowarn for %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
        ret = cnss_request_firmware_update_timer(plat_priv, (((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8));
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_aux\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to load AUX image: %s\n\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
            return ret;
        }
        (*(aux_mem)).va = dma_alloc_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(aux_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(aux_mem)).va).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_load_aux\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to allocate memory for AUX, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(aux_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(aux_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 6670
unsafe extern "C" fn cnss_pci_free_aux_mem(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut aux_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).aux_mem)) as *mut cnss_fw_mem);
    if ((!((*(aux_mem)).va).is_null()) && (((*(aux_mem)).size) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_free_aux_mem\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Freeing memory for AUX, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), (*(aux_mem)).va, (((&raw mut (*(aux_mem)).pa)) as *mut u64), (*(aux_mem)).size);
        dma_free_coherent((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (*(aux_mem)).size, (*(aux_mem)).va, (*(aux_mem)).pa);
    }
    (*(aux_mem)).va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(aux_mem)).pa = (0 as u64);
    (*(aux_mem)).size = (0 as u64);
}

// source line 6694
unsafe extern "C" fn cnss_print_thread_trace(mut task: *mut task_struct) {
    let mut spaces: i32 = (4 as i32);
    let mut entries: [u64; 32] = { let mut __init: [u64; 32] = core::mem::zeroed();
__init[0] = (0 as u64);
__init };
    let mut nr_entries: u32 = (0 as u32);
    let mut max_entries: u32 = (((32 as i32)) as u32);
    let mut skip: i32 = (0 as i32);
    nr_entries = stack_trace_save_tsk(task, (((&raw mut (entries))) as *mut u64), max_entries, ((skip) as u32));
    stack_trace_print((((((&raw mut (entries))) as *mut u64)) as *const u64), nr_entries, spaces);
}

// source line 6743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_fw_boot_timeout_hdlr(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fw_boot_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Timeout waiting for FW ready indication\n\0".as_ptr()) as *mut u8));
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return;
    }
    cnss_print_thread_trace((*(plat_priv)).cnss_event_work_task);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_fw_boot_timeout_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore FW ready timeout for calibration mode\n\0".as_ptr()) as *mut u8));
        return;
    }
    cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
}

// source line 6767
unsafe extern "C" fn cnss_pci_deinit_smmu(mut pci_priv: *mut cnss_pci_data) {
    cnss_unregister_iommu_fault_handler(pci_priv);
    (*(pci_priv)).iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
}

// source line 6773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_iova(mut pci_priv: *mut cnss_pci_data, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((*(pci_priv)).smmu_iova_len) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(addr)) = (*(pci_priv)).smmu_iova_start;
    (*(size)) = (*(pci_priv)).smmu_iova_len;
    return (0 as i32);
}

// source line 6787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_iova_info(mut dev: *mut device, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    return cnss_pci_get_iova(pci_priv, addr, size);
}

// source line 6796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_iova_ipa(mut pci_priv: *mut cnss_pci_data, mut addr: *mut u64, mut size: *mut u64) -> i32 {
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(((*(pci_priv)).smmu_iova_ipa_len) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(addr)) = (*(pci_priv)).smmu_iova_ipa_start;
    (*(size)) = (*(pci_priv)).smmu_iova_ipa_len;
    return (0 as i32);
}

// source line 6810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_is_smmu_s1_enabled(mut pci_priv: *mut cnss_pci_data) -> bool {
    if !(pci_priv).is_null() {
        return ((*(pci_priv)).smmu_s1_enable) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_smmu_s1_enabled(mut dev: *mut device) -> bool {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    return cnss_pci_is_smmu_s1_enabled(pci_priv);
}

// source line 6826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_smmu_get_domain(mut dev: *mut device) -> *mut iommu_domain {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    if (!(!(pci_priv).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    }
    return (*(pci_priv)).iommu_domain;
}

// source line 6837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_smmu_map(mut dev: *mut device, mut paddr: u64, mut iova_addr: *mut u32, mut size: u64) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut iova: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    let mut flag: i32 = (3 as i32);
    let mut root_port: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut root_of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dma_coherent: bool = ((0 as i32)) != 0;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!(!(iova_addr).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"iova_addr is NULL, paddr %pa, size %zu\n\0".as_ptr()) as *mut u8), (((&raw mut (paddr))) as *mut u64), size);
        return ((22 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    len = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((size).wrapping_add(paddr))).wrapping_sub({ let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    iova = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((*(pci_priv)).smmu_iova_ipa_current).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    if ((((((*(pci_priv)).iommu_geometry) as i32)) != 0) && (((iova) >= ((((*(pci_priv)).smmu_iova_ipa_start).wrapping_add((*(pci_priv)).smmu_iova_ipa_len)))))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"No IOVA space to map, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(pci_priv)).smmu_iova_ipa_start)) as *mut u64), (*(pci_priv)).smmu_iova_ipa_len);
        return ((12 as i32)).wrapping_neg();
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        root_port = pcie_find_root_port((*(pci_priv)).pci_dev);
        if (!(!(root_port).is_null())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Root port is null, so dma_coherent is disabled\n\0".as_ptr()) as *mut u8));
        } else {
            root_of_node = ((*(root_port)).dev).of_node;
            if ((!(root_of_node).is_null()) && (!((*(root_of_node)).parent).is_null())) {
                dma_coherent = of_property_read_bool((((*(root_of_node)).parent) as *const device_node), ((b"dma-coherent\0".as_ptr()) as *const u8));
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"dma-coherent is %s\n\0".as_ptr()) as *mut u8), (if (((dma_coherent) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
                if dma_coherent {
                    { let __old = flag; let __nv = (__old | ((4 as i32))); flag = __nv; __nv };
                }
            }
        }
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IOMMU map: iova %lx, len %zu\n\0".as_ptr()) as *mut u8), iova, len);
    ret = cnss_iommu_map((*(pci_priv)).iommu_domain, iova, { let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, len, flag);
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PA to IOVA mapping failed, ret %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    (*(pci_priv)).smmu_iova_ipa_current = ((iova).wrapping_add(len));
    (*(iova_addr)) = ((((((iova).wrapping_add(paddr))).wrapping_sub({ let mut __x: u64 = paddr;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))) as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_map\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IOMMU map: iova_addr %lx\n\0".as_ptr()) as *mut u8), (*(iova_addr)));
    return (0 as i32);
}

// source line 6910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_smmu_unmap(mut dev: *mut device, mut iova_addr: u32, mut size: u64) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    let mut iova: u64 = 0 as u64;
    let mut unmapped: u64 = 0 as u64;
    let mut len: u64 = 0 as u64;
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    iova = { let mut __x: u32 = iova_addr;
((((__x) as u64)).wrapping_sub({ let __a: u64 = ((__x) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
    len = { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((size).wrapping_add(((iova_addr) as u64)))).wrapping_sub(iova))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) };
    if ((iova) >= ((((*(pci_priv)).smmu_iova_ipa_start).wrapping_add((*(pci_priv)).smmu_iova_ipa_len)))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_unmap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Out of IOVA space to unmap, iova %lx, smmu_iova_ipa_start %pad, smmu_iova_ipa_len %zu\n\0".as_ptr()) as *mut u8), iova, (((&raw mut (*(pci_priv)).smmu_iova_ipa_start)) as *mut u64), (*(pci_priv)).smmu_iova_ipa_len);
        return ((12 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_unmap\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"IOMMU unmap: iova %lx, len %zu\n\0".as_ptr()) as *mut u8), iova, len);
    unmapped = iommu_unmap((*(pci_priv)).iommu_domain, iova, len);
    if ((unmapped) != (len)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_smmu_unmap\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"IOMMU unmap failed, unmapped = %zu, requested = %zu\n\0".as_ptr()) as *mut u8), unmapped, len);
        return ((22 as i32)).wrapping_neg();
    }
    (*(pci_priv)).smmu_iova_ipa_current = iova;
    return (0 as i32);
}

// source line 6946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_soc_info(mut dev: *mut device, mut info: *mut cnss_soc_info) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(info)).va = (*(pci_priv)).bar;
    (*(info)).pa = (*((((((((&raw mut (*((*(pci_priv)).pci_dev)).resource)) as *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *mut resource))).start;
    (*(info)).chip_id = ((*(plat_priv)).chip_info).chip_id;
    (*(info)).chip_family = ((*(plat_priv)).chip_info).chip_family;
    (*(info)).board_id = ((*(plat_priv)).board_info).board_id;
    (*(info)).soc_id = ((*(plat_priv)).soc_info).soc_id;
    (*(info)).fw_version = ((*(plat_priv)).fw_version_info).fw_version;
    sized_strscpy((((&raw mut (*(info)).fw_build_timestamp)) as *mut u8), (((((&raw mut ((*(plat_priv)).fw_version_info).fw_build_timestamp)) as *mut u8)) as *const u8), (33 as u64));
    memcpy((((((&raw mut (*(info)).device_version)) as *mut cnss_device_version)) as *mut core::ffi::c_void), (((((&raw mut (*(plat_priv)).device_version)) as *mut cnss_device_version)) as *const core::ffi::c_void), (16u64));
    memcpy((((((&raw mut (*(info)).dev_mem_info)) as *mut [cnss_dev_mem_info; 4])) as *mut core::ffi::c_void), (((((&raw mut (*(plat_priv)).dev_mem_info)) as *mut [cnss_dev_mem_info; 4])) as *const core::ffi::c_void), (64u64));
    memcpy((((((&raw mut (*(info)).fw_build_id)) as *mut [u8; 129])) as *mut core::ffi::c_void), (((((&raw mut (*(plat_priv)).fw_build_id)) as *mut [u8; 129])) as *const core::ffi::c_void), (129u64));
    return (0 as i32);
}

// source line 6979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_user_msi_assignment(mut pci_priv: *mut cnss_pci_data, mut user_name: *mut u8, mut num_vectors: *mut i32, mut user_base_data: *mut u32, mut base_vector: *mut u32) -> i32 {
    return cnss_get_user_msi_assignment((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), user_name, num_vectors, user_base_data, base_vector);
}

// source line 6992
unsafe extern "C" fn cnss_pci_irq_set_affinity_hint(mut pci_priv: *mut cnss_pci_data, mut vec: u32, mut cpumask: *const cpumask) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    ret = irq_set_affinity_hint(((pci_irq_vector(pci_dev, vec)) as u32), cpumask);
    return ret;
}

// source line 7005
unsafe extern "C" fn cnss_pci_enable_msi(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut num_vectors: i32 = 0 as i32;
    let mut msi_config: *mut cnss_msi_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_msi_config);
    let mut irq_flag: u32 = 0 as u32;
    '__lbl_out: {
        '__lbl_reset_msi_config: {
            '__lbl_free_msi_vector: {
                ret = (0 as i32);
                pci_dev = (*(pci_priv)).pci_dev;
                plat_priv = (*(pci_priv)).plat_priv;
                irq_flag = (((2 as i32)) as u32);
                if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
                    return (0 as i32);
                }
                if cnss_pci_is_force_one_msi(pci_priv) {
                    ret = cnss_pci_get_one_msi_assignment(pci_priv);
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_msi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"force one msi\n\0".as_ptr()) as *mut u8));
                } else {
                    ret = cnss_pci_get_msi_assignment(pci_priv);
                }
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_msi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get MSI assignment, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                msi_config = (*(pci_priv)).msi_config;
                if (!(!(msi_config).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_msi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"msi_config is NULL!\n\0".as_ptr()) as *mut u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if ((!(plat_priv).is_null()) && (((((*(plat_priv)).msix_supported) as i32)) != 0)) {
                    { let __old = irq_flag; let __nv = (__old | ((((4 as i32)) as u32))); irq_flag = __nv; __nv };
                }
                num_vectors = pci_alloc_irq_vectors(pci_dev, (((*(msi_config)).total_vectors) as u32), (((*(msi_config)).total_vectors) as u32), irq_flag);
                if ((((num_vectors) != ((*(msi_config)).total_vectors))) && ((!(cnss_pci_fallback_one_msi(pci_priv, (((&raw mut (num_vectors))) as *mut i32)))))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_msi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get enough MSI vectors (%d), available vectors = %d\0".as_ptr()) as *mut u8), (*(msi_config)).total_vectors, num_vectors);
                    if ((num_vectors) >= ((0 as i32))) {
                        ret = ((22 as i32)).wrapping_neg();
                    }
                    break '__lbl_reset_msi_config;
                }
                if cnss_pci_is_one_msi(pci_priv) {
                    ret = cnss_pci_irq_set_affinity_hint(pci_priv, (0 as u32), get_cpu_mask((0 as u32)));
                    if (ret) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_msi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to affinize irq vector to CPU0\n\0".as_ptr()) as *mut u8));
                        break '__lbl_free_msi_vector;
                    }
                }
                if (cnss_pci_config_msi_addr(pci_priv)) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_msi_vector;
                }
                if (cnss_pci_config_msi_data(pci_priv)) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_msi_vector;
                }
                return (0 as i32);
            } // label: free_msi_vector
            if cnss_pci_is_one_msi(pci_priv) {
                cnss_pci_irq_set_affinity_hint(pci_priv, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const cpumask));
            }
            pci_free_irq_vectors((*(pci_priv)).pci_dev);
        } // label: reset_msi_config
        (*(pci_priv)).msi_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_msi_config);
    } // label: out
    return ret;
    0 as i32
}

// source line 7091
unsafe extern "C" fn cnss_pci_disable_msi(mut pci_priv: *mut cnss_pci_data) {
    if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
        return;
    }
    if cnss_pci_is_one_msi(pci_priv) {
        cnss_pci_irq_set_affinity_hint(pci_priv, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const cpumask));
    }
    pci_free_irq_vectors((*(pci_priv)).pci_dev);
}

// source line 7102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_user_msi_assignment(mut dev: *mut device, mut user_name: *mut u8, mut num_vectors: *mut i32, mut user_base_data: *mut u32, mut base_vector: *mut u32) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut msi_config: *mut cnss_msi_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_msi_config);
    let mut idx: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                pci_priv = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
                if (!(!(pci_priv).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                msi_config = (*(pci_priv)).msi_config;
                if (!(!(msi_config).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_user_msi_assignment\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"MSI is not supported.\n\0".as_ptr()) as *mut u8));
                    return ((22 as i32)).wrapping_neg();
                }
                idx = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((idx) < ((*(msi_config)).total_users)))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (!(((strcmp(((user_name) as *const u8), ((((*((*(msi_config)).users).wrapping_offset((idx) as isize))).name) as *const u8))) == ((0 as i32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                (*(num_vectors)) = ((*((*(msi_config)).users).wrapping_offset((idx) as isize))).num_vectors;
                (*(user_base_data)) = ((((*((*(msi_config)).users).wrapping_offset((idx) as isize))).base_vector).wrapping_add((*(pci_priv)).msi_ep_base_data));
                (*(base_vector)) = ((*((*(msi_config)).users).wrapping_offset((idx) as isize))).base_vector;
                if ({ let __lp = ((((((&raw mut (print_optimize).msi_log_chk)) as *mut i32)).wrapping_offset((idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0 {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_user_msi_assignment\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Assign MSI to user: %s, num_vectors: %d, user_base_data: %u, base_vector: %u\n\0".as_ptr()) as *mut u8), user_name, (*(num_vectors)), (*(user_base_data)), (*(base_vector)));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: skip_print
            2 => {
                return (0 as i32);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_user_msi_assignment\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to find MSI assignment for %s!\n\0".as_ptr()) as *mut u8), user_name);
                return ((22 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_msi_irq(mut dev: *mut device, mut vector: u32) -> i32 {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut irq_num: i32 = pci_irq_vector(pci_dev, vector);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_msi_irq\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get IRQ number %d for vector index %d\n\0".as_ptr()) as *mut u8), irq_num, vector);
    return irq_num;
}

// source line 7155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_is_one_msi(mut dev: *mut device) -> bool {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(to_pci_dev(((dev) as *const device)));
    if (!(!(pci_priv).is_null())) {
        return ((0 as i32)) != 0;
    }
    return cnss_pci_is_one_msi(pci_priv);
}

// source line 7166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_msi_address(mut pci_priv: *mut cnss_pci_data, mut msi_addr_low: *mut u32, mut msi_addr_high: *mut u32) -> i32 {
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut control: u16 = 0 as u16;
    if (((!(!(pci_priv).is_null()))) || ((!(!((*(pci_priv)).msi_config).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    pci_dev = (*(pci_priv)).pci_dev;
    if (!(!(pci_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (pci_dev::__bf_get_msix_enabled(((pci_dev) as *const pci_dev))) != 0 {
        (*(msi_addr_low)) = (*(pci_priv)).msix_addr;
        (*(msi_addr_high)) = (0 as u32);
        if (!(({ let __lp = ((&raw mut (print_optimize).msi_addr_chk)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0)) {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_msi_address\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get MSI low addr = 0x%x, high addr = 0x%x\n\0".as_ptr()) as *mut u8), (*(msi_addr_low)), (*(msi_addr_high)));
        }
        return (0 as i32);
    }
    pci_read_config_word(((pci_dev) as *const pci_dev), (((((*(pci_dev)).msi_cap) as i32)).wrapping_add((2 as i32))), (((&raw mut (control))) as *mut u16));
    pci_read_config_dword(((pci_dev) as *const pci_dev), (((((*(pci_dev)).msi_cap) as i32)).wrapping_add((4 as i32))), msi_addr_low);
    if (((((control) as i32)) & ((128 as i32)))) != 0 {
        pci_read_config_dword(((pci_dev) as *const pci_dev), (((((*(pci_dev)).msi_cap) as i32)).wrapping_add((8 as i32))), msi_addr_high);
    } else {
        (*(msi_addr_high)) = (0 as u32);
    }
    if (!(({ let __lp = ((&raw mut (print_optimize).msi_addr_chk)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_msi_address\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get MSI low addr = 0x%x, high addr = 0x%x\n\0".as_ptr()) as *mut u8), (*(msi_addr_low)), (*(msi_addr_high)));
    }
    return (0 as i32);
}

// source line 7207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_get_msi_address(mut dev: *mut device, mut msi_addr_low: *mut u32, mut msi_addr_high: *mut u32) {
    let mut pci_dev: *mut pci_dev = to_pci_dev(((dev) as *const device));
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    if (!(!(pci_dev).is_null())) {
        return;
    }
    pci_priv = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        return;
    }
    cnss_pci_get_msi_address(pci_priv, msi_addr_low, msi_addr_high);
}

// source line 7224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_get_wake_msi(mut pci_priv: *mut cnss_pci_data) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut num_vectors: i32 = 0 as i32;
    let mut user_base_data: u32 = 0 as u32;
    let mut base_vector: u32 = 0 as u32;
    if (!(!(pci_priv).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as u32);
    }
    ret = cnss_get_user_msi_assignment((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), ((b"WAKE\0".as_ptr()) as *mut u8), (((&raw mut (num_vectors))) as *mut i32), (((&raw mut (user_base_data))) as *mut u32), (((&raw mut (base_vector))) as *mut u32));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_wake_msi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"WAKE MSI is not valid\n\0".as_ptr()) as *mut u8));
        return (0 as u32);
    }
    return user_base_data;
}

// source line 7244
#[inline(always)]
unsafe extern "C" fn cnss_pci_set_dma_mask(mut pci_dev: *mut pci_dev, mut mask: u64) -> i32 {
    return dma_set_mask((((&raw mut (*(pci_dev)).dev)) as *mut device), mask);
}

// source line 7249
#[inline(always)]
unsafe extern "C" fn cnss_pci_set_coherent_dma_mask(mut pci_dev: *mut pci_dev, mut mask: u64) -> i32 {
    return dma_set_coherent_mask((((&raw mut (*(pci_dev)).dev)) as *mut device), mask);
}

// source line 7267
unsafe extern "C" fn cnss_pci_enable_bus(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut device_id: u16 = 0 as u16;
    '__lbl_out: {
        '__lbl_disable_device: {
            '__lbl_release_region: {
                ret = (0 as i32);
                pci_dev = (*(pci_priv)).pci_dev;
                pci_read_config_word(((pci_dev) as *const pci_dev), (2 as i32), (((&raw mut (device_id))) as *mut u16));
                if ((((device_id) as u32)) != ((*((*(pci_priv)).pci_device_id)).device)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI device ID mismatch, config ID: 0x%x, probe ID: 0x%x\n\0".as_ptr()) as *mut u8), ((device_id) as i32), (*((*(pci_priv)).pci_device_id)).device);
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                ret = pci_assign_resource(pci_dev, (0 as i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013Failed to assign PCI resource, err = %d\n\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_out;
                }
                ret = pci_enable_device(pci_dev);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable PCI device, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                ret = pci_request_region(pci_dev, (0 as i32), ((b"cnss\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to request PCI region, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_disable_device;
                }
                match ((((device_id) as i32)) as i128) {
                    62 | 4354 => '__kf_sw_1: {
                        (*(pci_priv)).dma_bit_mask = (4294967295 as u64);
                        break '__kf_sw_1;
                    },
                    4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
                        (*(pci_priv)).dma_bit_mask = (68719476735 as u64);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        (*(pci_priv)).dma_bit_mask = (4294967295 as u64);
                        break '__kf_sw_1;
                    },
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Set PCI DMA MASK (0x%llx)\n\0".as_ptr()) as *mut u8), (*(pci_priv)).dma_bit_mask);
                ret = cnss_pci_set_dma_mask(pci_dev, (*(pci_priv)).dma_bit_mask);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set PCI DMA mask, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_release_region;
                }
                ret = cnss_pci_set_coherent_dma_mask(pci_dev, (*(pci_priv)).dma_bit_mask);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set PCI coherent DMA mask, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_release_region;
                }
                (*(pci_priv)).bar = pci_iomap(pci_dev, (0 as i32), (0 as u64));
                if (!(!((*(pci_priv)).bar).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enable_bus\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to do PCI IO map!\n\0".as_ptr()) as *mut u8));
                    ret = ((5 as i32)).wrapping_neg();
                    break '__lbl_release_region;
                }
                pci_save_state(pci_dev);
                (*(pci_priv)).default_state = pci_store_saved_state(pci_dev);
                pci_set_master(pci_dev);
                return (0 as i32);
            } // label: release_region
            pci_release_region(pci_dev, (0 as i32));
        } // label: disable_device
        pci_disable_device(pci_dev);
    } // label: out
    return ret;
    0 as i32
}

// source line 7356
unsafe extern "C" fn cnss_pci_disable_bus(mut pci_priv: *mut cnss_pci_data) {
    let mut pci_dev: *mut pci_dev = (*(pci_priv)).pci_dev;
    pci_clear_master(pci_dev);
    pci_load_and_free_saved_state(pci_dev, (((&raw mut (*(pci_priv)).saved_state)) as *mut *mut pci_saved_state));
    pci_load_and_free_saved_state(pci_dev, (((&raw mut (*(pci_priv)).default_state)) as *mut *mut pci_saved_state));
    if !((*(pci_priv)).bar).is_null() {
        pci_iounmap(pci_dev, (*(pci_priv)).bar);
        (*(pci_priv)).bar = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    pci_release_region(pci_dev, (0 as i32));
    if (pci_is_enabled(pci_dev)) != 0 {
        pci_disable_device(pci_dev);
    }
}

// source line 7374
unsafe extern "C" fn cnss_pci_dump_qdss_reg(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut i: i32 = 0 as i32;
    let mut array_size: i32 = (((4 as u64)) as i32);
    let mut gfp: u32 = (3264 as u32);
    let mut reg_offset: u32 = 0 as u32;
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0)) {
        gfp = (2080 as u32);
    }
    if (!(!((*(plat_priv)).qdss_reg).is_null())) {
        (*(plat_priv)).qdss_reg = ((devm_kzalloc((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((4u64)).wrapping_mul(((array_size) as u64))), gfp)) as *mut u32);
        if (!(!((*(plat_priv)).qdss_reg).is_null())) {
            return;
        }
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_qdss_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump qdss registers\n\0".as_ptr()) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*((((&raw mut (qdss_csr))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_1; }
            reg_offset = (((((29364224 as i32)) as u32)).wrapping_add(((*((((&raw mut (qdss_csr))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset));
            if (cnss_pci_reg_read(pci_priv, reg_offset, (((((*(plat_priv)).qdss_reg).wrapping_offset((i) as isize))) as *mut u32))) != 0 {
                return;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_qdss_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"%s[0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), ((*((((&raw mut (qdss_csr))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, reg_offset, (*((*(plat_priv)).qdss_reg).wrapping_offset((i) as isize)));
        }
    }
}

// source line 7404
unsafe extern "C" fn cnss_pci_dump_ce_reg(mut pci_priv: *mut cnss_pci_data, mut ce: u32) {
    let mut i: i32 = 0 as i32;
    let mut ce_base: u32 = ((ce).wrapping_mul((((8192 as i32)) as u32)));
    let mut reg_offset: u32 = 0 as u32;
    let mut src_ring_base: u32 = 0 as u32;
    let mut dst_ring_base: u32 = 0 as u32;
    let mut cmn_base: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    match (((*(pci_priv)).device_id) as i128) {
        4353 => '__kf_sw_1: {
            src_ring_base = (((10485760 as i32)) as u32);
            dst_ring_base = (((10489856 as i32)) as u32);
            cmn_base = (((10584064 as i32)) as u32);
            break '__kf_sw_1;
        },
        4355 => '__kf_sw_1: {
            src_ring_base = (((28835840 as i32)) as u32);
            dst_ring_base = (((28839936 as i32)) as u32);
            cmn_base = (((28934144 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    match ((ce) as i128) {
        9 | 10 => '__kf_sw_2: {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(!(((*((((&raw mut (ce_src))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_3; }
                    reg_offset = ((((src_ring_base).wrapping_add(ce_base))).wrapping_add(((*((((&raw mut (ce_src))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset));
                    if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut (val))) as *mut u32))) != 0 {
                        return;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_ce_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CE_%02d_%s[0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), ce, ((*((((&raw mut (ce_src))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, reg_offset, val);
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(!(((*((((&raw mut (ce_dst))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_4; }
                    reg_offset = ((((dst_ring_base).wrapping_add(ce_base))).wrapping_add(((*((((&raw mut (ce_dst))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset));
                    if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut (val))) as *mut u32))) != 0 {
                        return;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_ce_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CE_%02d_%s[0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), ce, ((*((((&raw mut (ce_dst))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, reg_offset, val);
                }
            }
            break '__kf_sw_2;
        },
        12 => '__kf_sw_2: {
            {
                i = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(!(((*((((&raw mut (ce_cmn))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name).is_null()) { break '__kf_loop_5; }
                    reg_offset = ((cmn_base).wrapping_add(((*((((&raw mut (ce_cmn))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).offset));
                    if (cnss_pci_reg_read(pci_priv, reg_offset, (((&raw mut (val))) as *mut u32))) != 0 {
                        return;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_ce_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"CE_COMMON_%s[0x%x] = 0x%x\n\0".as_ptr()) as *mut u8), ((*((((&raw mut (ce_cmn))) as *mut cnss_pci_reg)).wrapping_offset((i) as isize))).name, reg_offset, val);
                }
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_ce_reg\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported CE[%d] registers dump\n\0".as_ptr()) as *mut u8), ce);
        },
    }
}

// source line 7459
unsafe extern "C" fn cnss_pci_dump_debug_reg(mut pci_priv: *mut cnss_pci_data) {
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_dump_debug_reg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Start to dump debug registers\n\0".as_ptr()) as *mut u8));
    cnss_mhi_debug_reg_dump(pci_priv);
    cnss_pci_bhi_debug_reg_dump(pci_priv);
    cnss_pci_soc_scratch_reg_dump(pci_priv);
    cnss_pci_dump_ce_reg(pci_priv, (((12 as i32)) as u32));
    cnss_pci_dump_ce_reg(pci_priv, (((9 as i32)) as u32));
    cnss_pci_dump_ce_reg(pci_priv, (((10 as i32)) as u32));
}

// source line 7474
unsafe extern "C" fn cnss_pci_assert_host_sol(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = cnss_get_host_sol_value((*(pci_priv)).plat_priv);
        if (ret) != 0 {
            if ((ret) < ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_assert_host_sol\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host SOL functionality is not enabled\n\0".as_ptr()) as *mut u8));
                return ret;
            } else {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_assert_host_sol\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host SOL is already high\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            }
        }
        if ((cnss_get_dev_sol_value((*(pci_priv)).plat_priv)) == ((0 as i32))) {
            return ((11 as i32)).wrapping_neg();
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_assert_host_sol\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Assert host SOL GPIO to retry RDDM, expecting link down\n\0".as_ptr()) as *mut u8));
        cnss_set_host_sol_value((*(pci_priv)).plat_priv, (1 as i32));
    } // label: out
    __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_assert_host_sol\0".as_ptr()) as *const u8), (7502 as i32));
    return (0 as i32);
    0 as i32
}

// source line 7506
unsafe extern "C" fn cnss_pci_mhi_reg_dump(mut pci_priv: *mut cnss_pci_data) {
    if (!((cnss_pci_check_link_status(pci_priv)) != 0)) {
        cnss_mhi_debug_reg_dump(pci_priv);
    }
    cnss_pci_bhi_debug_reg_dump(pci_priv);
    cnss_pci_soc_scratch_reg_dump(pci_priv);
    cnss_pci_dump_misc_reg(pci_priv);
    cnss_pci_dump_shadow_reg(pci_priv);
}

// source line 7517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_recover_link_post_sol(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut mhi_ee: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                retry = (0 as i32);
                mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                ret = cnss_resume_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_post_sol\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume PCI link post host sol, err= %d\n\0".as_ptr()) as *mut u8), ret);
                    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                    cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
                    return ret;
                }
                mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                if (cnss_pci_check_link_status(pci_priv)) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_post_sol\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI Link is down, skip to recovery\n\0".as_ptr()) as *mut u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                msleep((((20 as i32)) as u32));
                mhi_ee = mhi_get_exec_env((*(pci_priv)).mhi_ctrl);
                if ((mhi_ee) == ((((3 as i32)) as u32))) {
                    __cnss_del_rddm_timer(pci_priv, ((b"cnss_pci_recover_link_post_sol\0".as_ptr()) as *const u8), (7548 as i32));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_post_sol\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device in RDDM after link recovery, try to collect dump\n\0".as_ptr()) as *mut u8));
                    if (!(test_and_set_bit((((9 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64)))) {
                        cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((2 as i32)) as u32));
                    }
                    return (0 as i32);
                } else {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((20 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_post_sol\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Wait for RDDM after link recovery, retry #%d, Device EE: %d\n\0".as_ptr()) as *mut u8), retry, mhi_ee);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                cnss_mhi_debug_reg_dump(pci_priv);
                cnss_pci_bhi_debug_reg_dump(pci_priv);
                cnss_pci_soc_scratch_reg_dump(pci_priv);
                cnss_pci_soc_reset_cause_reg_dump(pci_priv);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: recovery
            2 => {
                cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_recover_link_down(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut mhi_ee: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as i32);
                match (((*(pci_priv)).device_id) as i128) {
                    4353 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        return ((95 as i32)).wrapping_neg();
                    },
                }
                ret = ((wait_for_completion_timeout((((&raw mut (*(pci_priv)).wake_event_complete)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)))) as i32);
                if (!((ret) != 0)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Timeout waiting for wake event after link down\n\0".as_ptr()) as *mut u8));
                }
                mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                ret = cnss_suspend_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                }
                mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                ret = cnss_resume_pci_link(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to resume PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    __cnss_del_rddm_timer(pci_priv, ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (7610 as i32));
                    if (!((cnss_pci_assert_host_sol(pci_priv)) != 0)) {
                        mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                        return (0 as i32);
                    }
                    mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                    return ret;
                }
                mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    return ((22 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                if (cnss_pci_check_link_status(pci_priv)) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI Link is down, skip to recovery\n\0".as_ptr()) as *mut u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                msleep((((20 as i32)) as u32));
                mhi_ee = mhi_get_exec_env((*(pci_priv)).mhi_ctrl);
                if ((mhi_ee) == ((((3 as i32)) as u32))) {
                    __cnss_del_rddm_timer(pci_priv, ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (7640 as i32));
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device in RDDM after link recovery, try to collect dump\n\0".as_ptr()) as *mut u8));
                    if (!(test_and_set_bit((((9 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64)))) {
                        cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((2 as i32)) as u32));
                    }
                    return (0 as i32);
                } else {
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((20 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_recover_link_down\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Wait for RDDM after link recovery, retry #%d, Device EE: %d\n\0".as_ptr()) as *mut u8), retry, mhi_ee);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                cnss_mhi_debug_reg_dump(pci_priv);
                cnss_pci_bhi_debug_reg_dump(pci_priv);
                cnss_pci_soc_scratch_reg_dump(pci_priv);
                cnss_pci_soc_reset_cause_reg_dump(pci_priv);
                if (!((cnss_pci_assert_host_sol(pci_priv)) != 0)) {
                    return (0 as i32);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: recovery
            2 => {
                cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 7667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_force_fw_assert_hdlr(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    '__lbl_runtime_pm_put: {
        '__lbl_mhi_reg_dump: {
            if (!(!(pci_priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            plat_priv = (*(pci_priv)).plat_priv;
            if (!(!(plat_priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                return ((22 as i32)).wrapping_neg();
            }
            ret = cnss_pci_pm_runtime_get_sync(pci_priv, (0 as u32));
            if ((ret) < ((0 as i32))) {
                break '__lbl_runtime_pm_put;
            }
            if (!((*(pci_priv)).is_smmu_fault)) {
                cnss_pci_mhi_reg_dump(pci_priv);
            }
            ret = cnss_pci_check_link_status(pci_priv);
            if (ret) != 0 {
                cnss_pci_link_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device));
                cnss_pci_pm_runtime_mark_last_busy(pci_priv);
                cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
                return (0 as i32);
            }
            ret = cnss_pci_set_mhi_state(pci_priv, (((8 as i32)) as u32));
            if (ret) != 0 {
                if (*(pci_priv)).is_smmu_fault {
                    cnss_pci_mhi_reg_dump(pci_priv);
                    (*(pci_priv)).is_smmu_fault = ((0 as i32)) != 0;
                }
                if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_fw_assert_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MHI is not powered on, ignore RDDM failure\n\0".as_ptr()) as *mut u8));
                    cnss_pci_pm_runtime_mark_last_busy(pci_priv);
                    cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
                    return (0 as i32);
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_fw_assert_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Failed to trigger RDDM, err = %d\n\0".as_ptr()) as *mut u8), ret);
                if (!((cnss_pci_assert_host_sol(pci_priv)) != 0)) {
                    cnss_pci_pm_runtime_mark_last_busy(pci_priv);
                    cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
                    return (0 as i32);
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_force_fw_assert_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending Host Reset Req\n\0".as_ptr()) as *mut u8));
                if (!((cnss_mhi_force_reset(pci_priv)) != 0)) {
                    ret = (0 as i32);
                    break '__lbl_mhi_reg_dump;
                }
                cnss_pci_dump_debug_reg(pci_priv);
                cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (0 as u32));
                ret = (0 as i32);
                break '__lbl_runtime_pm_put;
            }
        } // label: mhi_reg_dump
        if (*(pci_priv)).is_smmu_fault {
            cnss_pci_mhi_reg_dump(pci_priv);
            (*(pci_priv)).is_smmu_fault = ((0 as i32)) != 0;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_force_fw_assert_hdlr\0".as_ptr()) as *const u8), (7747 as i32));
        }
    } // label: runtime_pm_put
    cnss_pci_pm_runtime_mark_last_busy(pci_priv);
    cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
    return ret;
    0 as i32
}

// source line 7755
unsafe extern "C" fn cnss_pci_add_dump_seg(mut pci_priv: *mut cnss_pci_data, mut dump_seg: *mut cnss_dump_seg, mut r#type: u32, mut seg_no: i32, mut va: *mut core::ffi::c_void, mut dma: u64, mut size: u64) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut dev: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut pa: u64 = 0 as u64;
    (*(dump_seg)).address = dma;
    (*(dump_seg)).v_address = va;
    (*(dump_seg)).size = size;
    (*(dump_seg)).r#type = r#type;
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_add_dump_seg\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Seg: %x, va: %pK, dma: %pa, size: 0x%zx\n\0".as_ptr()) as *mut u8), seg_no, va, (((&raw mut (dma))) as *mut u64), size);
    if ((((r#type) == ((((3 as i32)) as u32)))) || ((cnss_va_to_pa(dev, size, va, dma, (((&raw mut (pa))) as *mut u64), (64 as u64))) != 0)) {
        return;
    }
    cnss_minidump_add_region(plat_priv, r#type, seg_no, va, pa, size);
}

// source line 7778
unsafe extern "C" fn cnss_pci_remove_dump_seg(mut pci_priv: *mut cnss_pci_data, mut dump_seg: *mut cnss_dump_seg, mut r#type: u32, mut seg_no: i32, mut va: *mut core::ffi::c_void, mut dma: u64, mut size: u64) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut dev: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut pa: u64 = 0 as u64;
    cnss_va_to_pa(dev, size, va, dma, (((&raw mut (pa))) as *mut u64), (64 as u64));
    cnss_minidump_remove_region(plat_priv, r#type, seg_no, va, pa, size);
}

// source line 7791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_call_driver_uevent(mut pci_priv: *mut cnss_pci_data, mut status: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut uevent_data: cnss_uevent_data = core::mem::zeroed::<cnss_uevent_data>();
    let mut driver_ops: *mut cnss_wlan_driver = (*(pci_priv)).driver_ops;
    if (((!(!(driver_ops).is_null()))) || ((!(((*(driver_ops)).update_event).is_some())))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_uevent\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Hang event driver ops is NULL\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_call_driver_uevent\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Calling driver uevent: %d\n\0".as_ptr()) as *mut u8), status);
    (uevent_data).status = status;
    (uevent_data).data = data;
    return (((*(driver_ops)).update_event).unwrap_unchecked())((*(pci_priv)).pci_dev, (((&raw mut (uevent_data))) as *mut cnss_uevent_data));
}

// source line 7811
unsafe extern "C" fn cnss_pci_send_hang_event(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut hang_event: cnss_hang_event = core::mem::zeroed::<cnss_hang_event>();
    let mut hang_data_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut offset: u64 = 0 as u64;
    let mut length: u16 = 0 as u16;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        plat_priv = (*(pci_priv)).plat_priv;
        fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
        hang_data_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        offset = (0 as u64);
        length = (0 as u16);
        i = (0 as i32);
        if (((!(!(fw_mem).is_null()))) || ((!(((*(plat_priv)).fw_mem_seg_len) != 0)))) {
            return;
        }
        memset((((((&raw mut (hang_event))) as *mut cnss_hang_event)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        match (((*(pci_priv)).device_id) as i128) {
            4353 => '__kf_sw_1: {
                offset = (((3145344 as i32)) as u64);
                length = (((384 as i32)) as u16);
                break '__kf_sw_1;
            },
            4355 => '__kf_sw_1: {
                if ((*(plat_priv)).hang_event_data_len) != 0 {
                    offset = (((*(plat_priv)).hang_data_addr_offset) as u64);
                    length = (*(plat_priv)).hang_event_data_len;
                } else {
                    offset = (((2096768 as i32)) as u64);
                    length = (((384 as i32)) as u16);
                }
                break '__kf_sw_1;
            },
            4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
                offset = (((*(plat_priv)).hang_data_addr_offset) as u64);
                length = (*(plat_priv)).hang_event_data_len;
                break '__kf_sw_1;
            },
            4354 => '__kf_sw_1: {
                offset = (((511616 as i32)) as u64);
                length = (((384 as i32)) as u16);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_send_hang_event\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Skip Hang Event Data as unsupported Device ID received: %d\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id);
                return;
            },
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_2; }
                if ((((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) && (!(((*(fw_mem).wrapping_offset((i) as isize))).va).is_null())) {
                    if (!(((offset) <= (((((*(fw_mem).wrapping_offset((i) as isize))).size).wrapping_sub(((length) as u64))))))) {
                        break '__lbl_exit;
                    }
                    hang_data_va = (((((*(fw_mem).wrapping_offset((i) as isize))).va) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
                    (hang_event).hang_event_data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((hang_data_va) as *const core::ffi::c_void), ((length) as u64), (2080 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((hang_data_va) as *const core::ffi::c_void), ((length) as u64), (2080 as u32));
}
_res } };
                    if (!(!((hang_event).hang_event_data).is_null())) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_send_hang_event\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Hang data memory alloc failed\n\0".as_ptr()) as *mut u8));
                        return;
                    }
                    (hang_event).hang_event_data_len = length;
                    break '__kf_loop_2;
                }
            }
        }
        cnss_pci_call_driver_uevent(pci_priv, (((5 as i32)) as u32), (((((&raw mut (hang_event))) as *mut cnss_hang_event)) as *mut core::ffi::c_void));
        kfree((((hang_event).hang_event_data) as *const core::ffi::c_void));
        (hang_event).hang_event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        return;
    } // label: exit
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_send_hang_event\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Invalid hang event params, offset:0x%x, length:0x%x\n\0".as_ptr()) as *mut u8), (*(plat_priv)).hang_data_addr_offset, (((*(plat_priv)).hang_event_data_len) as i32));
}

// source line 7893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_collect_host_dump_info(mut pci_priv: *mut cnss_pci_data) {
    let mut ssr_entry: *mut cnss_ssr_driver_dump_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_ssr_driver_dump_entry);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut num_entries_loaded: u64 = (0 as u64);
    let mut x: i32 = 0 as i32;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    ssr_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((5472 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((5472 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cnss_ssr_driver_dump_entry);
    if (!(!(ssr_entry).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_host_dump_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"ssr_entry malloc failed\0".as_ptr()) as *mut u8));
        return;
    }
    if ((!((*(pci_priv)).driver_ops).is_null()) && (((*((*(pci_priv)).driver_ops)).collect_driver_dump).is_some())) {
        ret = (((*((*(pci_priv)).driver_ops)).collect_driver_dump).unwrap_unchecked())((*(pci_priv)).pci_dev, ssr_entry, (((&raw mut (num_entries_loaded))) as *mut u64));
    }
    if (!((ret) != 0)) {
        {
            x = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = x; let __nv = (__old).wrapping_add(1); x = __nv; __old }; }
                if !(((((x) as u64)) < (num_entries_loaded))) { break '__kf_loop_1; }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_host_dump_info\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Idx:%d, ptr: %p, name: %s, size: %d\n\0".as_ptr()) as *mut u8), x, ((*(ssr_entry).wrapping_offset((x) as isize))).buffer_pointer, (((&raw mut ((*(ssr_entry).wrapping_offset((x) as isize))).region_name)) as *mut u8), ((*(ssr_entry).wrapping_offset((x) as isize))).buffer_size);
            }
        }
        cnss_do_host_ramdump(plat_priv, ssr_entry, num_entries_loaded);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_host_dump_info\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Host SSR elf dump collection feature disabled\n\0".as_ptr()) as *mut u8));
    }
    kfree(((ssr_entry) as *const core::ffi::c_void));
}

// source line 7931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_collect_dump_info(mut pci_priv: *mut cnss_pci_data, mut in_panic: bool) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut dump_data: *mut cnss_dump_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dump_data);
    let mut dump_seg: *mut cnss_dump_seg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_dump_seg);
    let mut fw_image: *mut image_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut image_info);
    let mut rddm_image: *mut image_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut image_info);
    let mut fw_mem: *mut cnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rtpm_resume_vote: bool = false;
    '__lbl_out: {
        '__lbl_skip_dump: {
            plat_priv = (*(pci_priv)).plat_priv;
            dump_data = (((&raw mut ((*(plat_priv)).ramdump_info_v2).dump_data)) as *mut cnss_dump_data);
            dump_seg = ((((*(plat_priv)).ramdump_info_v2).dump_data_vaddr) as *mut cnss_dump_seg);
            fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
            ret = (0 as i32);
            rtpm_resume_vote = ((0 as i32)) != 0;
            if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((11 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
                cnss_pci_send_hang_event(pci_priv);
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"RAM dump is already collected, skip\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MHI is not initialized, skip\n\0".as_ptr()) as *mut u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if (!(cnss_is_device_powered_on(plat_priv))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device is already powered off, skip\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            }
            if (!(in_panic)) {
                mutex_lock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                ret = cnss_pci_check_link_status(pci_priv);
                if (ret) != 0 {
                    if ((ret) != (((13 as i32)).wrapping_neg())) {
                        mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                        break '__lbl_out;
                    }
                    if (*(plat_priv)).rc_pm_control {
                        set_bit((((15 as i32)) as i64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *mut u64));
                        rtpm_resume_vote = ((1 as i32)) != 0;
                        if ((cnss_pci_pm_runtime_get_sync(pci_priv, (0 as u32))) < ((0 as i32))) {
                            clear_bit((((15 as i32)) as i64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *mut u64));
                            mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                            break '__lbl_out;
                        }
                        clear_bit((((15 as i32)) as i64), (((((&raw mut ((*(plat_priv)).ctrl_params).quirks)) as *mut u64)) as *mut u64));
                    } else {
                        if (cnss_pci_resume_bus(pci_priv)) != 0 {
                            mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
                            break '__lbl_out;
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex));
            } else {
                if (cnss_pci_check_link_status(pci_priv)) != 0 {
                    break '__lbl_out;
                }
                { let __lp = ((&raw mut (*((*(pci_priv)).mhi_ctrl)).timeout_ms)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
            }
            cnss_mhi_debug_reg_dump(pci_priv);
            cnss_pci_bhi_debug_reg_dump(pci_priv);
            cnss_pci_soc_scratch_reg_dump(pci_priv);
            cnss_pci_dump_misc_reg(pci_priv);
            cnss_rddm_trigger_debug(pci_priv);
            ret = mhi_download_rddm_image((*(pci_priv)).mhi_ctrl, in_panic);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Failed to download RDDM image, err = %d\n\0".as_ptr()) as *mut u8), ret);
                cnss_mhi_debug_reg_dump(pci_priv);
                cnss_pci_bhi_debug_reg_dump(pci_priv);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Sending Host Reset Req\n\0".as_ptr()) as *mut u8));
                ret = cnss_mhi_force_reset(pci_priv);
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Host Reset Req ret %d\n\0".as_ptr()) as *mut u8), ret);
                if (!((ret) != 0)) {
                    clear_bit((((9 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                    __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (8018 as i32));
                    cnss_rddm_trigger_check(pci_priv);
                    cnss_pci_dump_debug_reg(pci_priv);
                    ret = ((11 as i32)).wrapping_neg();
                } else {
                    cnss_mhi_debug_reg_dump(pci_priv);
                    cnss_pci_bhi_debug_reg_dump(pci_priv);
                }
                break '__lbl_out;
            }
            cnss_rddm_trigger_check(pci_priv);
            fw_image = (*((*(pci_priv)).mhi_ctrl)).fbc_image;
            rddm_image = (*((*(pci_priv)).mhi_ctrl)).rddm_image;
            (*(dump_data)).nentries = (0 as i32);
            if ((*(plat_priv)).qdss_mem_seg_len) != 0 {
                cnss_pci_dump_qdss_reg(pci_priv);
            }
            cnss_mhi_dump_sfr(pci_priv);
            if (!(!(dump_seg).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((4 as i32)) as u32), (((4 as i32)) as u32), ((b"FW image dump collection not setup\0".as_ptr()) as *mut u8));
                break '__lbl_skip_dump;
            }
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Collect FW image dump segment, nentries %d\n\0".as_ptr()) as *mut u8), (*(fw_image)).entries);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(fw_image)).entries))) { break '__kf_loop_1; }
                    cnss_pci_add_dump_seg(pci_priv, dump_seg, (0 as u32), i, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).buf, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).dma_addr, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).len);
                    { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                }
            }
            { let __lp = ((&raw mut (*(dump_data)).nentries)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(fw_image)).entries) as i32)); *__lp = __nv; __nv };
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Collect RDDM image dump segment, nentries %d\n\0".as_ptr()) as *mut u8), (*(rddm_image)).entries);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(rddm_image)).entries))) { break '__kf_loop_2; }
                    cnss_pci_add_dump_seg(pci_priv, dump_seg, (((1 as i32)) as u32), i, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).buf, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).dma_addr, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).len);
                    { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                }
            }
            { let __lp = ((&raw mut (*(dump_data)).nentries)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((((*(rddm_image)).entries) as i32)); *__lp = __nv; __nv };
            {
                { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_3; }
                    if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32))) {
                        if (((((*(fw_mem).wrapping_offset((i) as isize))).attrs) & ((64 as u64)))) != 0 {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Collect remote heap dump segment\n\0".as_ptr()) as *mut u8));
                            cnss_pci_add_dump_seg(pci_priv, dump_seg, (((2 as i32)) as u32), j, ((*(fw_mem).wrapping_offset((i) as isize))).va, ((*(fw_mem).wrapping_offset((i) as isize))).pa, ((*(fw_mem).wrapping_offset((i) as isize))).size);
                            { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                            { let __lp = ((&raw mut (*(dump_data)).nentries)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                        } else {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Skip remote heap dumps as it is non-contiguous\n\0".as_ptr()) as *mut u8));
                        }
                    } else {
                        if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_dump_info\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Collect CAL memory dump segment\n\0".as_ptr()) as *mut u8));
                            cnss_pci_add_dump_seg(pci_priv, dump_seg, (((3 as i32)) as u32), j, ((*(fw_mem).wrapping_offset((i) as isize))).va, ((*(fw_mem).wrapping_offset((i) as isize))).pa, ((*(fw_mem).wrapping_offset((i) as isize))).size);
                            { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                            { let __lp = ((&raw mut (*(dump_data)).nentries)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                        }
                    }
                }
            }
            if (((*(dump_data)).nentries) > ((0 as i32))) {
                ((*(plat_priv)).ramdump_info_v2).dump_data_valid = (((1 as i32)) as u8);
            }
            cnss_pci_set_mhi_state(pci_priv, (((10 as i32)) as u32));
        } // label: skip_dump
        complete((((&raw mut (*(plat_priv)).rddm_complete)) as *mut completion));
    } // label: out
    if rtpm_resume_vote {
        cnss_pci_pm_runtime_mark_last_busy(pci_priv);
        cnss_pci_pm_runtime_put_autosuspend(pci_priv, (0 as u32));
    }
    if (((!(in_panic))) && ((((((*(plat_priv)).xdump_helper).dumping_bt_over_wl) as i32)) != 0)) {
        ((*(plat_priv)).xdump_helper).dumping_bt_over_wl = (0 as u8);
        cnss_genl_send_xdump_bt_over_wl_resp(ret);
    }
    return ret;
    0 as i32
}

// source line 8117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_clear_dump_info(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut dump_seg: *mut cnss_dump_seg = ((((*(plat_priv)).ramdump_info_v2).dump_data_vaddr) as *mut cnss_dump_seg);
    let mut fw_image: *mut image_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut image_info);
    let mut rddm_image: *mut image_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut image_info);
    let mut fw_mem: *mut cnss_fw_mem = (((&raw mut (*(plat_priv)).fw_mem)) as *mut cnss_fw_mem);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!(!(dump_seg).is_null())) {
        return;
    }
    fw_image = (*((*(pci_priv)).mhi_ctrl)).fbc_image;
    rddm_image = (*((*(pci_priv)).mhi_ctrl)).rddm_image;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fw_image)).entries))) { break '__kf_loop_1; }
            cnss_pci_remove_dump_seg(pci_priv, dump_seg, (0 as u32), i, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).buf, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).dma_addr, ((*((*(fw_image)).mhi_buf).wrapping_offset((i) as isize))).len);
            { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rddm_image)).entries))) { break '__kf_loop_2; }
            cnss_pci_remove_dump_seg(pci_priv, dump_seg, (((1 as i32)) as u32), i, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).buf, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).dma_addr, ((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).len);
            { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
        }
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(plat_priv)).fw_mem_seg_len))) { break '__kf_loop_3; }
            if ((((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((1 as i32)) as u32)))) && ((((((*(fw_mem).wrapping_offset((i) as isize))).attrs) & ((64 as u64)))) != 0)) {
                cnss_pci_remove_dump_seg(pci_priv, dump_seg, (((2 as i32)) as u32), j, ((*(fw_mem).wrapping_offset((i) as isize))).va, ((*(fw_mem).wrapping_offset((i) as isize))).pa, ((*(fw_mem).wrapping_offset((i) as isize))).size);
                { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            } else {
                if ((((*(fw_mem).wrapping_offset((i) as isize))).r#type) == ((((4 as i32)) as u32))) {
                    cnss_pci_remove_dump_seg(pci_priv, dump_seg, (((3 as i32)) as u32), j, ((*(fw_mem).wrapping_offset((i) as isize))).va, ((*(fw_mem).wrapping_offset((i) as isize))).pa, ((*(fw_mem).wrapping_offset((i) as isize))).size);
                    { let __old = dump_seg; let __nv = (__old).wrapping_offset(1); dump_seg = __nv; __old };
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                }
            }
        }
    }
    (((*(plat_priv)).ramdump_info_v2).dump_data).nentries = (0 as i32);
    ((*(plat_priv)).ramdump_info_v2).dump_data_valid = (0 as u8);
}

// source line 8171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_device_crashed(mut pci_priv: *mut cnss_pci_data) {
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_device_crashed\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if (!(!(plat_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_device_crashed\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"plat_priv is NULL\n\0".as_ptr()) as *mut u8));
        return;
    }
    if ((*(plat_priv)).recovery_enabled) != 0 {
        cnss_pci_collect_host_dump_info(pci_priv);
    }
    cnss_recovery_handler(plat_priv);
}

// source line 8197
unsafe extern "C" fn cnss_mhi_pm_runtime_get(mut mhi_ctrl: *mut mhi_controller) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    return cnss_pci_pm_runtime_get(pci_priv, (((1 as i32)) as u32));
}

// source line 8204
unsafe extern "C" fn cnss_mhi_pm_runtime_put_noidle(mut mhi_ctrl: *mut mhi_controller) {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    cnss_pci_pm_runtime_put_noidle(pci_priv, (((1 as i32)) as u32));
}

// source line 8211
unsafe extern "C" fn cnss_pci_update_fw_name(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    match (((*(pci_priv)).device_id) as i128) {
        4353 => '__kf_sw_1: {
            if ((((*(plat_priv)).device_version).major_version) < ((((2 as i32)) as u32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_fw_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Device ID:version (0x%lx:%d) is not supported\n\0".as_ptr()) as *mut u8), (*(pci_priv)).device_id, ((*(plat_priv)).device_version).major_version);
                return ((22 as i32)).wrapping_neg();
            }
            cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"amss20.bin\0".as_ptr()) as *mut u8));
            snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"amss20.bin\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            match ((((*(plat_priv)).device_version).major_version) as i128) {
                2 => '__kf_sw_2: {
                    cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"amss20.bin\0".as_ptr()) as *mut u8));
                    snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"amss20.bin\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"amss.bin\0".as_ptr()) as *mut u8));
                    snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"amss.bin\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        4354 => '__kf_sw_1: {
            if (((*(plat_priv)).driver_mode) == ((((1 as i32)) as u32))) {
                cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"genoaftm.bin\0".as_ptr()) as *mut u8));
                snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"genoaftm.bin\0".as_ptr()) as *const u8));
            } else {
                cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"amss.bin\0".as_ptr()) as *mut u8));
                snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"amss.bin\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_pci_add_fw_prefix_name(pci_priv, (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), ((b"amss.bin\0".as_ptr()) as *mut u8));
            snprintf((((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8), (((40 as i32)) as u64), ((b"amss.bin\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_update_fw_name\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"FW name is %s, FW fallback name is %s\n\0".as_ptr()) as *mut u8), (((&raw mut (*(plat_priv)).firmware_name)) as *mut u8), (((&raw mut (*(plat_priv)).fw_fallback_name)) as *mut u8));
    return (0 as i32);
}

// source line 8284
unsafe extern "C" fn cnss_mhi_notify_status_to_str(mut status: u32) -> *mut u8 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IDLE\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"RDDM\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"SYS_ERROR\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"FATAL_ERROR\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"MISSION_MODE\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 8307
unsafe extern "C" fn cnss_dev_rddm_timeout_hdlr(mut t: *mut timer_list) {
    let mut pci_priv: *mut cnss_pci_data = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((416 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pci_data) };
    let mut mhi_ee: u32 = 0 as u32;
    let mut rddm_timeout_cnt: i32 = 0 as i32;
    if (!(!(pci_priv).is_null())) {
        return;
    }
    rddm_timeout_cnt = atomic_inc_return((((&raw mut (*(pci_priv)).rddm_timeout_cnt)) as *mut atomic_t));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_rddm_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"fatal: Timeout waiting for RDDM notification, driver state 0x%lx (%d)\n\0".as_ptr()) as *mut u8), (*((*(pci_priv)).plat_priv)).driver_state, rddm_timeout_cnt);
    if ((rddm_timeout_cnt) >= ((2 as i32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_rddm_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Trigger TIMEOUT recovery on continuous RDDM timeout\n\0".as_ptr()) as *mut u8));
        cnss_mhi_debug_reg_dump(pci_priv);
        cnss_pci_bhi_debug_reg_dump(pci_priv);
        cnss_pci_soc_scratch_reg_dump(pci_priv);
        cnss_pci_soc_reset_cause_reg_dump(pci_priv);
        cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        if ((cnss_get_host_sol_value((*(pci_priv)).plat_priv)) == ((1 as i32))) {
            cnss_driver_event_post((*(pci_priv)).plat_priv, (((21 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        return;
    }
    mhi_ee = mhi_get_exec_env((*(pci_priv)).mhi_ctrl);
    if ((mhi_ee) == ((0 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_rddm_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Device MHI EE is PBL, unable to collect dump\n\0".as_ptr()) as *mut u8));
    }
    if ((mhi_ee) == ((((3 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_rddm_timeout_hdlr\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Device MHI EE is RDDM, try to collect dump\n\0".as_ptr()) as *mut u8));
        if (!(test_and_set_bit((((9 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64)))) {
            cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((2 as i32)) as u32));
        }
    } else {
        cnss_mhi_debug_reg_dump(pci_priv);
        cnss_pci_bhi_debug_reg_dump(pci_priv);
        cnss_pci_soc_scratch_reg_dump(pci_priv);
        cnss_pci_soc_reset_cause_reg_dump(pci_priv);
        if (!((cnss_pci_assert_host_sol(pci_priv)) != 0)) {
            return;
        }
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_dev_rddm_timeout_hdlr\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Trigger TIMEOUT recovery\n\0".as_ptr()) as *mut u8));
        cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), (((3 as i32)) as u32));
    }
}

// source line 8366
unsafe extern "C" fn cnss_boot_debug_timeout_hdlr(mut t: *mut timer_list) {
    let mut pci_priv: *mut cnss_pci_data = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((464 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cnss_pci_data) };
    if (!(!(pci_priv).is_null())) {
        return;
    }
    if (cnss_pci_check_link_status(pci_priv)) != 0 {
        return;
    }
    if (cnss_pci_is_device_down((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device))) != 0 {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if cnss_mhi_scan_rddm_cookie(pci_priv, (3405695694 as u32)) {
        return;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_boot_debug_timeout_hdlr\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Dump MHI/PBL/SBL debug data every %ds during MHI power on\n\0".as_ptr()) as *mut u8), (7 as i32));
    cnss_mhi_debug_reg_dump(pci_priv);
    cnss_pci_bhi_debug_reg_dump(pci_priv);
    cnss_pci_soc_scratch_reg_dump(pci_priv);
    cnss_pci_dump_bl_sram_mem(pci_priv);
    mod_timer((((&raw mut (*(pci_priv)).boot_debug_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((7000 as i32)) as u32)))));
}

// source line 8397
unsafe extern "C" fn cnss_pci_handle_mhi_sys_err(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    cnss_ignore_qmi_failure(((1 as i32)) != 0);
    set_bit((((11 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
    reinit_completion((((&raw mut (*(pci_priv)).wake_event_complete)) as *mut completion));
    __cnss_start_rddm_timer(pci_priv, ((b"cnss_pci_handle_mhi_sys_err\0".as_ptr()) as *const u8), (8405 as i32));
    cnss_pci_update_status(pci_priv, (((4 as i32)) as u32));
    return (0 as i32);
}

// source line 8411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_handle_dev_sol_irq(mut pci_priv: *mut cnss_pci_data) -> i32 {
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_handle_dev_sol_irq\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci priv is null\n\0".as_ptr()) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    return cnss_pci_handle_mhi_sys_err(pci_priv);
}

// source line 8421
unsafe extern "C" fn cnss_mhi_notify_status(mut mhi_ctrl: *mut mhi_controller, mut reason: u32) {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut cnss_reason: u32 = 0 as u32;
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_notify_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"pci_priv is NULL\0".as_ptr()) as *mut u8));
        return;
    }
    plat_priv = (*(pci_priv)).plat_priv;
    if ((reason) != ((0 as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_notify_status\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"MHI status cb is called with reason %s(%d)\n\0".as_ptr()) as *mut u8), cnss_mhi_notify_status_to_str(reason), reason);
    }
    match ((reason) as i128) {
        0 | 6 => '__kf_sw_1: {
            return;
        },
        8 => '__kf_sw_1: {
            cnss_ignore_qmi_failure(((1 as i32)) != 0);
            set_bit((((11 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
            cnss_pci_update_status(pci_priv, (((4 as i32)) as u32));
            cnss_reason = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            cnss_pci_handle_mhi_sys_err(pci_priv);
            return;
        },
        4 => '__kf_sw_1: {
            cnss_ignore_qmi_failure(((1 as i32)) != 0);
            set_bit((((11 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
            cnss_timer_delete((((&raw mut (*(plat_priv)).fw_boot_timer)) as *mut timer_list));
            __cnss_del_rddm_timer(pci_priv, ((b"cnss_mhi_notify_status\0".as_ptr()) as *const u8), (8457 as i32));
            cnss_pci_update_status(pci_priv, (((4 as i32)) as u32));
            if test_and_set_bit((((9 as i32)) as i64), (((((&raw mut (*(pci_priv)).mhi_state)) as *mut u64)) as *mut u64)) {
                return;
            }
            cnss_reason = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_notify_status\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unsupported MHI status cb reason: %d\n\0".as_ptr()) as *mut u8), reason);
            return;
        },
    }
    cnss_schedule_recovery((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), cnss_reason);
}

// source line 8480
unsafe extern "C" fn cnss_pci_get_mhi_msi(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut num_vectors: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut user_base_data: u32 = 0 as u32;
    let mut base_vector: u32 = 0 as u32;
    let mut irq: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut msi_data: u32 = 0 as u32;
    ret = cnss_get_user_msi_assignment((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), ((b"MHI\0".as_ptr()) as *mut u8), (((&raw mut (num_vectors))) as *mut i32), (((&raw mut (user_base_data))) as *mut u32), (((&raw mut (base_vector))) as *mut u32));
    if (ret) != 0 {
        return ret;
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_mhi_msi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Number of assigned MSI for MHI is %d, base vector is %d\n\0".as_ptr()) as *mut u8), num_vectors, base_vector);
    irq = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_vectors) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_vectors) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i32);
    if (!(!(irq).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_vectors))) { break '__kf_loop_1; }
            msi_data = ((base_vector).wrapping_add(((i) as u32)));
            (*(irq).wrapping_offset((i) as isize)) = cnss_get_msi_irq((((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device), msi_data);
        }
    }
    (*((*(pci_priv)).mhi_ctrl)).irq = irq;
    (*((*(pci_priv)).mhi_ctrl)).nr_irqs = ((num_vectors) as u32);
    return (0 as i32);
}

// source line 8511
unsafe extern "C" fn cnss_mhi_bw_scale(mut mhi_ctrl: *mut mhi_controller, mut link_info: *mut mhi_link_info) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    let mut plat_priv: *mut cnss_plat_data = (*(pci_priv)).plat_priv;
    let mut ret: i32 = (0 as i32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_bw_scale\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Setting link speed:0x%x, width:0x%x\n\0".as_ptr()) as *mut u8), (*(link_info)).target_link_speed, (*(link_info)).target_link_width);
    ret = cnss_pci_set_max_link_speed(pci_priv, (*(plat_priv)).rc_num, (((*(link_info)).target_link_speed) as u16));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_bw_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set target link speed to 0x%x, err = %d\n\0".as_ptr()) as *mut u8), (*(link_info)).target_link_speed, ret);
    }
    ret = cnss_pci_set_link_bandwidth(pci_priv, (((*(link_info)).target_link_speed) as u16), (((*(link_info)).target_link_width) as u16));
    if (ret) != 0 {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_mhi_bw_scale\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set link bandwidth, err = %d\n\0".as_ptr()) as *mut u8), ret);
        return ret;
    }
    (*(pci_priv)).def_link_speed = (((*(link_info)).target_link_speed) as u16);
    (*(pci_priv)).def_link_width = (((*(link_info)).target_link_width) as u16);
    (*(pci_priv)).cur_link_speed = (((*(link_info)).target_link_speed) as u16);
    return (0 as i32);
}

// source line 8552
unsafe extern "C" fn cnss_mhi_read_reg(mut mhi_ctrl: *mut mhi_controller, mut addr: *mut core::ffi::c_void, mut out: *mut u32) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    let mut tmp: u32 = readl_relaxed(((addr) as *const core::ffi::c_void));
    if ((((tmp) == ((!((0 as u32)))))) && ((cnss_pci_check_link_status(pci_priv)) != 0)) {
        return ((5 as i32)).wrapping_neg();
    }
    (*(out)) = tmp;
    return (0 as i32);
}

// source line 8569
unsafe extern "C" fn cnss_mhi_write_reg(mut mhi_ctrl: *mut mhi_controller, mut addr: *mut core::ffi::c_void, mut val: u32) {
    writel_relaxed(val, ((addr) as *mut core::ffi::c_void));
}

// source line 8581
unsafe extern "C" fn cnss_get_soc_info_pre_mhi(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut soc_info: u32 = 0 as u32;
    let mut device_version: *mut cnss_device_version = (((&raw mut (*((*(pci_priv)).plat_priv)).device_version)) as *mut cnss_device_version);
    soc_info = readl_relaxed(((((((*(pci_priv)).bar) as *mut u8).wrapping_offset(((548 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if ((((soc_info) == ((!((0 as u32)))))) && ((cnss_pci_check_link_status(pci_priv)) != 0)) {
        return ((5 as i32)).wrapping_neg();
    }
    (*(device_version)).family_number = ((((soc_info) & ((4026531840 as u32)))) >> (((28 as i32)) as u32));
    (*(device_version)).device_number = ((((soc_info) & ((((268369920 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(device_version)).major_version = ((((soc_info) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(device_version)).minor_version = ((soc_info) & ((((255 as i32)) as u32)));
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_get_soc_info_pre_mhi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Get device version info, family number: 0x%x, device number: 0x%x, major version: 0x%x, minor version: 0x%x\n\0".as_ptr()) as *mut u8), (*(device_version)).family_number, (*(device_version)).device_number, (*(device_version)).major_version, (*(device_version)).minor_version);
    { let __lp = ((&raw mut (*(device_version)).major_version)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((15 as i32)) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 8649
unsafe extern "C" fn cnss_pci_set_mhi_event_config_for_one_msi() {
}

// source line 8672
#[inline(always)]
unsafe extern "C" fn cnss_set_standard_elf(mut pci_priv: *mut cnss_pci_data) {
}

// source line 8678
unsafe extern "C" fn cnss_mhi_pm_runtime_get_sync(mut mhi_ctrl: *mut mhi_controller) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    return cnss_pci_pm_runtime_get_sync(pci_priv, (((1 as i32)) as u32));
}

// source line 8685
unsafe extern "C" fn cnss_mhi_pm_runtime_put_autosuspend(mut mhi_ctrl: *mut mhi_controller) -> i32 {
    let mut pci_priv: *mut cnss_pci_data = ((dev_get_drvdata((((*(mhi_ctrl)).cntrl_dev) as *const device))) as *mut cnss_pci_data);
    cnss_pci_pm_runtime_mark_last_busy(pci_priv);
    return cnss_pci_pm_runtime_put_autosuspend(pci_priv, (((1 as i32)) as u32));
}

// source line 8693
unsafe extern "C" fn cnss_is_tme_supported(mut pci_priv: *mut cnss_pci_data) -> bool {
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_is_tme_supported\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"pci_priv is NULL\0".as_ptr()) as *mut u8));
        return ((0 as i32)) != 0;
    }
    match (((*(pci_priv)).device_id) as i128) {
        4366 | 4370 | 4369 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 8717
unsafe extern "C" fn cnss_mhi_misc_init(mut pci_priv: *mut cnss_pci_data, mut mhi_ctrl: *mut mhi_controller) {
    (*(mhi_ctrl)).runtime_get_sync = Some(cnss_mhi_pm_runtime_get_sync);
    (*(mhi_ctrl)).runtime_put_autosuspend = Some(cnss_mhi_pm_runtime_put_autosuspend);
    (*(mhi_ctrl)).tme_supported_image = cnss_is_tme_supported(pci_priv);
    cnss_set_standard_elf(pci_priv);
}

// source line 8736
unsafe extern "C" fn cnss_pci_register_mhi(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut pci_dev: *mut pci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pci_dev);
    let mut mhi_ctrl: *mut mhi_controller = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_controller);
    let mut bar_start: u64 = 0 as u64;
    let mut cnss_mhi_config: *const mhi_controller_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const mhi_controller_config);
    '__lbl_free_mhi_ctrl: {
        '__lbl_free_mhi_irq: {
            '__lbl_unreg_mhi: {
                ret = (0 as i32);
                plat_priv = (*(pci_priv)).plat_priv;
                pci_dev = (*(pci_priv)).pci_dev;
                cnss_mhi_config = (((&raw const (cnss_mhi_config_default))) as *const mhi_controller_config);
                ret = cnss_qmi_init(plat_priv);
                if (ret) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
                    return (0 as i32);
                }
                mhi_ctrl = mhi_alloc_controller();
                if (!(!(mhi_ctrl).is_null())) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_register_mhi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid MHI controller context\n\0".as_ptr()) as *mut u8));
                    return ((22 as i32)).wrapping_neg();
                }
                (*(pci_priv)).mhi_ctrl = mhi_ctrl;
                (*(mhi_ctrl)).cntrl_dev = (((&raw mut (*(pci_dev)).dev)) as *mut device);
                (*(mhi_ctrl)).fw_image = (((((&raw mut (*(plat_priv)).firmware_name)) as *mut u8)) as *const u8);
                (*(mhi_ctrl)).regs = (*(pci_priv)).bar;
                (*(mhi_ctrl)).reg_len = (if ((*((((((((&raw mut (*((*(pci_priv)).pci_dev)).resource)) as *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *mut resource))).end) != 0 { resource_size((((((((((&raw mut (*((*(pci_priv)).pci_dev)).resource)) as *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *mut resource)) as *const resource)) } else { (0 as u64) });
                bar_start = (*((((((((&raw mut (*((*(pci_priv)).pci_dev)).resource)) as *mut resource)).wrapping_offset(((0 as i32)) as isize))) as *mut resource))).start;
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_register_mhi\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"BAR starts at %pa, length is %x\n\0".as_ptr()) as *mut u8), (((&raw mut (bar_start))) as *mut u64), (*(mhi_ctrl)).reg_len);
                ret = cnss_pci_get_mhi_msi(pci_priv);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_register_mhi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get MSI for MHI, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_free_mhi_ctrl;
                }
                if cnss_pci_is_one_msi(pci_priv) {
                    (*(mhi_ctrl)).irq_flags = (((2176 as i32)) as u64);
                    cnss_pci_set_mhi_event_config_for_one_msi();
                }
                if ((*(pci_priv)).smmu_s1_enable) != 0 {
                    (*(mhi_ctrl)).iova_start = (*(pci_priv)).smmu_iova_start;
                    (*(mhi_ctrl)).iova_stop = (((*(pci_priv)).smmu_iova_start).wrapping_add((*(pci_priv)).smmu_iova_len));
                } else {
                    (*(mhi_ctrl)).iova_start = (0 as u64);
                    (*(mhi_ctrl)).iova_stop = (*(pci_priv)).dma_bit_mask;
                }
                (*(mhi_ctrl)).status_cb = Some(cnss_mhi_notify_status);
                (*(mhi_ctrl)).runtime_get = Some(cnss_mhi_pm_runtime_get);
                (*(mhi_ctrl)).runtime_put = Some(cnss_mhi_pm_runtime_put_noidle);
                (*(mhi_ctrl)).read_reg = Some(cnss_mhi_read_reg);
                (*(mhi_ctrl)).write_reg = Some(cnss_mhi_write_reg);
                (*(mhi_ctrl)).rddm_size = ((*((*(pci_priv)).plat_priv)).ramdump_info_v2).ramdump_size;
                if (!(((*(mhi_ctrl)).rddm_size) != 0)) {
                    (*(mhi_ctrl)).rddm_size = (((4325376 as i32)) as u64);
                }
                if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
                    (*(mhi_ctrl)).sbl_size = (((262144 as i32)) as u64);
                } else {
                    (*(mhi_ctrl)).sbl_size = (((524288 as i32)) as u64);
                }
                (*(mhi_ctrl)).seg_len = (((524288 as i32)) as u64);
                (*(mhi_ctrl)).fbc_download = ((1 as i32)) != 0;
                ret = cnss_get_soc_info_pre_mhi(pci_priv);
                if (ret) != 0 {
                    break '__lbl_free_mhi_irq;
                }
                if (((((*(plat_priv)).device_id) <= ((((4355 as i32)) as u64)))) || ((((((*(plat_priv)).device_id) == ((((4359 as i32)) as u64)))) && (((((*(plat_priv)).device_version).major_version) == ((((1 as i32)) as u32))))))) {
                    if (((*(plat_priv)).device_id) == ((((4354 as i32)) as u64))) {
                        cnss_mhi_config = (((&raw const (cnss_mhi_config_genoa))) as *const mhi_controller_config);
                    } else {
                        cnss_mhi_config = (((&raw const (cnss_mhi_config_no_satellite))) as *const mhi_controller_config);
                    }
                }
                if (((*(plat_priv)).device_id) >= ((((4366 as i32)) as u64))) {
                    cnss_mhi_config = (((&raw const (cnss_mhi_config_no_diag))) as *const mhi_controller_config);
                }
                cnss_mhi_misc_init(pci_priv, mhi_ctrl);
                ret = mhi_register_controller(mhi_ctrl, cnss_mhi_config);
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_register_mhi\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register to MHI bus, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_free_mhi_irq;
                }
                if cnss_pci_get_drv_supported(pci_priv) {
                    cnss_mhi_controller_set_base(pci_priv, bar_start);
                }
                if (!((*(plat_priv)).no_bwscale)) {
                    cnss_mhi_controller_set_bw_scale_cb(pci_priv, Some(cnss_mhi_bw_scale));
                }
                ret = cnss_pci_update_fw_name(pci_priv);
                if (ret) != 0 {
                    break '__lbl_unreg_mhi;
                }
                return (0 as i32);
            } // label: unreg_mhi
            mhi_unregister_controller(mhi_ctrl);
        } // label: free_mhi_irq
        kfree((((*(mhi_ctrl)).irq) as *const core::ffi::c_void));
    } // label: free_mhi_ctrl
    mhi_free_controller(mhi_ctrl);
    return ret;
    0 as i32
}

// source line 8858
unsafe extern "C" fn cnss_pci_unregister_mhi(mut pci_priv: *mut cnss_pci_data) {
    let mut mhi_ctrl: *mut mhi_controller = (*(pci_priv)).mhi_ctrl;
    if (((*(pci_priv)).device_id) == ((((62 as i32)) as u32))) {
        return;
    }
    mhi_unregister_controller(mhi_ctrl);
    kfree((((*(mhi_ctrl)).irq) as *const core::ffi::c_void));
    (*(mhi_ctrl)).irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    mhi_free_controller(mhi_ctrl);
    (*(pci_priv)).mhi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mhi_controller);
}

// source line 8872
unsafe extern "C" fn cnss_pci_config_regs(mut pci_priv: *mut cnss_pci_data) {
    match (((*(pci_priv)).device_id) as i128) {
        4353 => '__kf_sw_1: {
            (*(pci_priv)).misc_reg_dev_mask = (0 as u64);
            (*(pci_priv)).wcss_reg = (((&raw mut (wcss_reg_access_seq))) as *mut cnss_misc_reg);
            (*(pci_priv)).pcie_reg = (((&raw mut (pcie_reg_access_seq))) as *mut cnss_misc_reg);
            (*(pci_priv)).wlaon_reg = (((&raw mut (wlaon_reg_access_seq))) as *mut cnss_misc_reg);
            (*(pci_priv)).syspm_reg = (((&raw mut (syspm_reg_access_seq))) as *mut cnss_misc_reg);
            cnss_pci_reg_write(pci_priv, (((31474228 as i32)) as u32), (3735884340 as u32));
            break '__kf_sw_1;
        },
        4355 => '__kf_sw_1: {
            (*(pci_priv)).misc_reg_dev_mask = (((1 as i32)) as u64);
            (*(pci_priv)).wlaon_reg = (((&raw mut (wlaon_reg_access_seq))) as *mut cnss_misc_reg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
}

// source line 8913
unsafe extern "C" fn cnss_pci_of_reserved_mem_device_init(mut pci_priv: *mut cnss_pci_data) -> i32 {
    let mut dev_pci: *mut device = (((&raw mut (*((*(pci_priv)).pci_dev)).dev)) as *mut device);
    let mut ret: i32 = of_reserved_mem_device_init(dev_pci);
    if (ret) != 0 {
        if ((ret) == (((22 as i32)).wrapping_neg())) {
            cnss_debug_ipc_log_print(cnss_ipc_log_long_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_of_reserved_mem_device_init\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Ignore, no specific reserved-memory assigned\n\0".as_ptr()) as *mut u8));
        } else {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_of_reserved_mem_device_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to init reserved mem device, err = %d\n\0".as_ptr()) as *mut u8), ret);
        }
    }
    if (!(!((*(dev_pci)).cma_area).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_of_reserved_mem_device_init\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Invalid CMA area\n\0".as_ptr()) as *mut u8));
    }
    return ret;
}

// source line 8936
unsafe extern "C" fn cnss_pci_wake_gpio_init(mut pci_priv: *mut cnss_pci_data) -> i32 {
    return (0 as i32);
}

// source line 8941
unsafe extern "C" fn cnss_pci_wake_gpio_deinit(mut pci_priv: *mut cnss_pci_data) {
}

// source line 9097
unsafe extern "C" fn cnss_try_suspend(mut plat_priv: *mut cnss_plat_data) -> i32 {
    return (0 as i32);
}

// source line 9119
unsafe extern "C" fn cnss_pci_get_dev_cfg_node(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut id: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut id_n: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((*(plat_priv)).dt_type) != ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    if (!(((*(plat_priv)).device_id) != 0)) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_dev_cfg_node\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid device id\n\0".as_ptr()) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        child = of_get_next_available_child(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((((*((*(plat_priv)).plat_dev)).dev).of_node) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            if (strcmp((*(child)).name, ((b"chip_cfg\0".as_ptr()) as *const u8))) != 0 {
                continue '__kf_loop_1;
            }
            id_n = of_property_count_u32_elems(((child) as *const device_node), ((b"supported-ids\0".as_ptr()) as *const u8));
            if ((id_n) <= ((0 as i32))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_dev_cfg_node\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Device id is NOT set\n\0".as_ptr()) as *mut u8));
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((id_n) as u32)))) { break '__kf_loop_2; }
                    ret = of_property_read_u32_index(((child) as *const device_node), ((b"supported-ids\0".as_ptr()) as *const u8), i, (((&raw mut (id))) as *mut u32));
                    if (ret) != 0 {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_dev_cfg_node\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to read supported ids\n\0".as_ptr()) as *mut u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                    if ((((id) as u64)) == ((*(plat_priv)).device_id)) {
                        (*(plat_priv)).dev_node = child;
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_get_dev_cfg_node\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"got node[%s@%d] for device[0x%x]\n\0".as_ptr()) as *mut u8), (*(child)).name, i, id);
                        return (0 as i32);
                    }
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 9187
unsafe extern "C" fn cnss_should_suspend_pwroff(mut pci_dev: *mut pci_dev) -> bool {
    return ((1 as i32)) != 0;
}

// source line 9254
unsafe extern "C" fn cnss_pci_downgrade_rc_speed(mut plat_priv: *mut cnss_plat_data, mut rc_num: u32) {
}

// source line 9259
unsafe extern "C" fn cnss_pci_restore_rc_speed(mut pci_priv: *mut cnss_pci_data) {
}

// source line 9264
unsafe extern "C" fn cnss_pci_link_retrain_trigger(mut pci_priv: *mut cnss_pci_data) {
}

// source line 9269
unsafe extern "C" fn cnss_pci_suspend_pwroff(mut pci_dev: *mut pci_dev) {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut rc_num: i32 = (*((*(pci_dev)).bus)).domain_nr;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    let mut ret: i32 = (0 as i32);
    let mut suspend_pwroff: bool = cnss_should_suspend_pwroff(pci_dev);
    plat_priv = cnss_get_plat_priv_by_rc_num(rc_num);
    if suspend_pwroff {
        ret = cnss_suspend_pci_link(pci_priv);
        if (ret) != 0 {
            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend_pwroff\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend PCI link, err = %d\n\0".as_ptr()) as *mut u8), ret);
        }
        cnss_power_off_device(plat_priv);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_suspend_pwroff\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"bus suspend and dev power off disabled for device [0x%x]\n\0".as_ptr()) as *mut u8), (((*(pci_dev)).device) as i32));
        cnss_pci_link_retrain_trigger(pci_priv);
    }
}

// source line 9292
unsafe extern "C" fn cnss_pci_probe(mut pci_dev: *mut pci_dev, mut id: *const pci_device_id) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rc_num: i32 = 0 as i32;
    let mut plat_priv: *mut cnss_plat_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_plat_data);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_out: {
        '__lbl_reset_ctx: {
            '__lbl_unregister_subsys: {
                '__lbl_unregister_ramdump: {
                    '__lbl_deinit_smmu: {
                        '__lbl_dereg_pci_event: {
                            '__lbl_disable_bus: {
                                '__lbl_disable_msi: {
                                    '__lbl_unreg_mhi: {
                                        '__lbl_probe_done: {
                                            ret = (0 as i32);
                                            dev = (((&raw mut (*(pci_dev)).dev)) as *mut device);
                                            rc_num = (*((*(pci_dev)).bus)).domain_nr;
                                            plat_priv = cnss_get_plat_priv_by_rc_num(rc_num);
                                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI is probing, vendor ID: 0x%x, device ID: 0x%x rc_num %d\n\0".as_ptr()) as *mut u8), (*(id)).vendor, (((*(pci_dev)).device) as i32), rc_num);
                                            if (!(!(plat_priv).is_null())) {
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Find match plat_priv with rc number failure\n\0".as_ptr()) as *mut u8));
                                                ret = ((19 as i32)).wrapping_neg();
                                                break '__lbl_out;
                                            }
                                            pci_priv = ((devm_kzalloc(dev, (720u64), (3264 as u32))) as *mut cnss_pci_data);
                                            if (!(!(pci_priv).is_null())) {
                                                ret = ((12 as i32)).wrapping_neg();
                                                break '__lbl_out;
                                            }
                                            (*(pci_priv)).pci_link_state = (((1 as i32)) as u8);
                                            (*(pci_priv)).plat_priv = plat_priv;
                                            (*(pci_priv)).pci_dev = pci_dev;
                                            (*(pci_priv)).pci_device_id = id;
                                            (*(pci_priv)).device_id = (((*(pci_dev)).device) as u32);
                                            (*(pci_priv)).pci_vendor_id = (*(pci_dev)).vendor;
                                            (*(pci_priv)).pci_subsystem_vendor = (*(pci_dev)).subsystem_vendor;
                                            (*(pci_priv)).pci_subsystem_device = (*(pci_dev)).subsystem_device;
                                            cnss_set_pci_priv(pci_dev, ((pci_priv) as *mut core::ffi::c_void));
                                            (*(plat_priv)).device_id = (((*(pci_dev)).device) as u64);
                                            (*(plat_priv)).bus_priv = ((pci_priv) as *mut core::ffi::c_void);
                                            {
                                                __mutex_init((((&raw mut (*(pci_priv)).bus_lock)) as *mut mutex), ((b"&pci_priv->bus_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                            }
                                            if ((*(plat_priv)).use_pm_domain) != 0 {
                                                (*(dev)).pm_domain = (((&raw mut (cnss_pm_domain))) as *mut dev_pm_domain);
                                            }
                                            ret = cnss_pci_get_dev_cfg_node(plat_priv);
                                            if (ret) != 0 {
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get device cfg node, err = %d\n\0".as_ptr()) as *mut u8), ret);
                                                break '__lbl_reset_ctx;
                                            }
                                            cnss_pci_get_wlaon_pwr_ctrl_info(pci_priv);
                                            cnss_get_bwscal_info(plat_priv);
                                            cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"no_bwscale: %d\n\0".as_ptr()) as *mut u8), (((*(plat_priv)).no_bwscale) as i32));
                                            cnss_pci_restore_rc_speed(pci_priv);
                                            cnss_get_sleep_clk_supported(plat_priv);
                                            ret = cnss_dev_specific_power_on(plat_priv);
                                            if ((ret) < ((0 as i32))) {
                                                break '__lbl_reset_ctx;
                                            }
                                            cnss_pci_of_reserved_mem_device_init(pci_priv);
                                            ret = cnss_register_subsys(plat_priv);
                                            if (ret) != 0 {
                                                break '__lbl_reset_ctx;
                                            }
                                            ret = cnss_register_ramdump(plat_priv);
                                            if (ret) != 0 {
                                                break '__lbl_unregister_subsys;
                                            }
                                            ret = cnss_pci_init_smmu(pci_priv);
                                            if (ret) != 0 {
                                                break '__lbl_unregister_ramdump;
                                            }
                                            cnss_pci_update_drv_supported(pci_priv);
                                            cnss_update_supported_link_info(pci_priv);
                                            init_completion((((&raw mut (*(pci_priv)).wake_event_complete)) as *mut completion));
                                            ret = cnss_reg_pci_event(pci_priv);
                                            if (ret) != 0 {
                                                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register PCI event, err = %d\n\0".as_ptr()) as *mut u8), ret);
                                                break '__lbl_deinit_smmu;
                                            }
                                            ret = cnss_pci_enable_bus(pci_priv);
                                            if (ret) != 0 {
                                                break '__lbl_dereg_pci_event;
                                            }
                                            ret = cnss_pci_enable_msi(pci_priv);
                                            if (ret) != 0 {
                                                break '__lbl_disable_bus;
                                            }
                                            ret = cnss_pci_register_mhi(pci_priv);
                                            if (ret) != 0 {
                                                break '__lbl_disable_msi;
                                            }
                                            match (((((*(pci_dev)).device) as i32)) as i128) {
                                                62 => '__kf_sw_1: {
                                                    pci_read_config_word(((pci_dev) as *const pci_dev), (8 as i32), (((&raw mut (*(pci_priv)).revision_id)) as *mut u16));
                                                    break '__kf_sw_1;
                                                },
                                                4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
                                                    if (((((((cnss_is_dual_wlan_enabled()) as i32)) != 0) && (((((*(plat_priv)).enumerate_done) as i32)) != 0))) || ((!(cnss_is_dual_wlan_enabled())))) {
                                                        cnss_pci_set_wlaon_pwr_ctrl(pci_priv, ((0 as i32)) != 0, ((0 as i32)) != 0, ((0 as i32)) != 0);
                                                    }
                                                    timer_init_key((((&raw mut (*(pci_priv)).dev_rddm_timer)) as *mut timer_list), Some(cnss_dev_rddm_timeout_hdlr), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                                    timer_init_key((((&raw mut (*(pci_priv)).boot_debug_timer)) as *mut timer_list), Some(cnss_boot_debug_timeout_hdlr), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                                    {
                                                        {
                                                            {
                                                                __init_work((((&raw mut (*((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                                (*((((&raw mut (*((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                                (*((((&raw mut (*((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(cnss_pci_time_sync_work_hdlr);
                                                            }
                                                        }
                                                        timer_init_key((((&raw mut (*((((&raw mut (*(pci_priv)).time_sync_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                                    }
                                                    cnss_pci_get_link_status(pci_priv);
                                                    cnss_pci_set_wlaon_pwr_ctrl(pci_priv, ((0 as i32)) != 0, ((1 as i32)) != 0, ((0 as i32)) != 0);
                                                    cnss_pci_wake_gpio_init(pci_priv);
                                                    break '__kf_sw_1;
                                                },
                                                _ => '__kf_sw_1: {
                                                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_probe\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Unknown PCI device found: 0x%x\n\0".as_ptr()) as *mut u8), (((*(pci_dev)).device) as i32));
                                                    ret = ((19 as i32)).wrapping_neg();
                                                    break '__lbl_unreg_mhi;
                                                },
                                            }
                                            cnss_pci_init_warm_reset_params(pci_priv);
                                            cnss_pci_config_regs(pci_priv);
                                            if (((((cnss_is_dual_wlan_enabled()) as i32)) != 0) && ((!((*(plat_priv)).enumerate_done)))) {
                                                break '__lbl_probe_done;
                                            }
                                            if (((*(plat_priv)).pwr_ctrl_mode) == ((0 as u32))) {
                                                cnss_pci_suspend_pwroff(pci_dev);
                                            }
                                        } // label: probe_done
                                        set_bit((((22 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
                                        return (0 as i32);
                                    } // label: unreg_mhi
                                    cnss_pci_unregister_mhi(pci_priv);
                                } // label: disable_msi
                                cnss_pci_disable_msi(pci_priv);
                            } // label: disable_bus
                            cnss_pci_disable_bus(pci_priv);
                        } // label: dereg_pci_event
                        cnss_dereg_pci_event(pci_priv);
                    } // label: deinit_smmu
                    cnss_pci_deinit_smmu(pci_priv);
                } // label: unregister_ramdump
                cnss_unregister_ramdump(plat_priv);
            } // label: unregister_subsys
            cnss_unregister_subsys(plat_priv);
        } // label: reset_ctx
        (*(plat_priv)).bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: out
    return ret;
    0 as i32
}

// source line 9456
unsafe extern "C" fn cnss_pci_remove(mut pci_dev: *mut pci_dev) {
    let mut pci_priv: *mut cnss_pci_data = cnss_get_pci_priv(pci_dev);
    let mut plat_priv: *mut cnss_plat_data = cnss_bus_dev_to_plat_priv((((&raw mut (*(pci_dev)).dev)) as *mut device));
    clear_bit((((22 as i32)) as i64), (((((&raw mut (*(plat_priv)).driver_state)) as *mut u64)) as *mut u64));
    cnss_pci_unregister_driver_hdlr(pci_priv);
    cnss_pci_free_aux_mem(pci_priv);
    cnss_pci_free_tme_lite_mem(pci_priv);
    cnss_pci_free_tme_opt_file_mem(pci_priv);
    cnss_pci_free_m3_mem(pci_priv);
    cnss_pci_free_fw_mem(pci_priv);
    cnss_pci_free_qdss_mem(pci_priv);
    match (((((*(pci_dev)).device) as i32)) as i128) {
        4352 | 4353 | 4354 | 4355 | 4359 | 4362 | 4366 | 4370 | 4369 => '__kf_sw_1: {
            cnss_pci_wake_gpio_deinit(pci_priv);
            cnss_timer_delete((((&raw mut (*(pci_priv)).boot_debug_timer)) as *mut timer_list));
            __cnss_del_rddm_timer(pci_priv, ((b"cnss_pci_remove\0".as_ptr()) as *const u8), (9483 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    cnss_pci_unregister_mhi(pci_priv);
    cnss_pci_disable_msi(pci_priv);
    cnss_pci_disable_bus(pci_priv);
    cnss_dereg_pci_event(pci_priv);
    cnss_pci_deinit_smmu(pci_priv);
    if !(plat_priv).is_null() {
        cnss_unregister_ramdump(plat_priv);
        cnss_unregister_subsys(plat_priv);
        (*(plat_priv)).bus_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } else {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_remove\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Plat_priv is null, Unable to unregister ramdump,subsys\n\0".as_ptr()) as *mut u8));
    }
}

// source line 9528
unsafe extern "C" fn cnss_pci_error_detected(mut pci_dev: *mut pci_dev, mut state: u32) -> u32 {
    let mut pci_priv: *mut cnss_pci_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnss_pci_data);
    if (!(!(pci_dev).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_error_detected\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"the pci_dev is NULL\n\0".as_ptr()) as *mut u8));
        return (((1 as i32)) as u32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_error_detected\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCI error detected, state = %u\n\0".as_ptr()) as *mut u8), state);
    pci_priv = cnss_get_pci_priv(pci_dev);
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_error_detected\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"the cnss_pci_data is NULL\n\0".as_ptr()) as *mut u8));
        return (((1 as i32)) as u32);
    }
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_error_detected\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"handle PCI link down\n\0".as_ptr()) as *mut u8));
    cnss_pci_handle_linkdown(pci_priv);
    return (((2 as i32)) as u32);
}

// source line 9568
unsafe extern "C" fn cnss_pci_enumerate(mut plat_priv: *mut cnss_plat_data, mut rc_num: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry = (0 as i32);
                if (((*(plat_priv)).device_id) == ((((4355 as i32)) as u64))) {
                    ret = cnss_pci_set_max_link_speed((((*(plat_priv)).bus_priv) as *mut cnss_pci_data), rc_num, (((2 as i32)) as u16));
                    if (((ret) != 0) && (((ret) != (((517 as i32)).wrapping_neg())))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enumerate\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to set max PCIe RC%x link speed to Gen2, err = %d\n\0".as_ptr()) as *mut u8), rc_num, ret);
                    }
                } else {
                    cnss_pci_downgrade_rc_speed(plat_priv, rc_num);
                }
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enumerate\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Trying to enumerate with PCIe RC%x\n\0".as_ptr()) as *mut u8), rc_num);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = _cnss_pci_enumerate(plat_priv, rc_num);
                if (ret) != 0 {
                    if ((ret) == (((517 as i32)).wrapping_neg())) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enumerate\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"PCIe RC driver is not ready, defer probe\n\0".as_ptr()) as *mut u8));
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enumerate\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to enable PCIe RC%x, err = %d\n\0".as_ptr()) as *mut u8), rc_num, ret);
                    if (({ let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }) < ((3 as i32))) {
                        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_enumerate\0".as_ptr()) as *const u8), (((7 as i32)) as u32), (((7 as i32)) as u32), ((b"Retry PCI link training #%d\n\0".as_ptr()) as *mut u8), retry);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                (*(plat_priv)).rc_num = rc_num;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: out
            2 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 9611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_init(mut plat_priv: *mut cnss_plat_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut prop: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut ret: i32 = 0 as i32;
    let mut prop_len: i32 = 0 as i32;
    let mut rc_count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_unreg_pci: {
            dev = (((&raw mut (*((*(plat_priv)).plat_dev)).dev)) as *mut device);
            ret = (0 as i32);
            prop_len = (0 as i32);
            prop = ((of_get_property((((*(dev)).of_node) as *const device_node), ((b"qcom,wlan-rc-num\0".as_ptr()) as *const u8), (((&raw mut (prop_len))) as *mut i32))) as *const u32);
            if (((!(!(prop).is_null()))) || ((!((prop_len) != 0)))) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to get PCIe RC number from DT\n\0".as_ptr()) as *mut u8));
                break '__lbl_out;
            }
            rc_count = (({ let __a: u64 = ((prop_len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (rc_count))) { break '__kf_loop_1; }
                    ret = cnss_pci_enumerate(plat_priv, __be32_to_cpup(((((prop).wrapping_offset((i) as isize))) as *const u32)));
                    if (!((ret) != 0)) {
                        break '__kf_loop_1;
                    } else {
                        if ((((ret) == (((517 as i32)).wrapping_neg()))) || ((((ret) != 0) && (((i) == (((rc_count).wrapping_sub((1 as i32))))))))) {
                            break '__lbl_out;
                        }
                    }
                }
            }
            ret = cnss_try_suspend(plat_priv);
            if (ret) != 0 {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to suspend, ret: %d\n\0".as_ptr()) as *mut u8), ret);
                break '__lbl_out;
            }
            if (!(cnss_driver_registered)) {
                ret = __pci_register_driver((((&raw mut (cnss_pci_driver))) as *mut pci_driver), (((&raw mut (__this_module))) as *mut module), ((b"cnss2\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to register to PCI framework, err = %d\n\0".as_ptr()) as *mut u8), ret);
                    break '__lbl_out;
                }
                if (((((cnss_pci_is_sync_probe()) as i32)) != 0) && ((!(!((*(plat_priv)).bus_priv).is_null())))) {
                    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_init\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Failed to probe PCI driver\n\0".as_ptr()) as *mut u8));
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_unreg_pci;
                }
                cnss_driver_registered = ((1 as i32)) != 0;
            }
            return (0 as i32);
        } // label: unreg_pci
        pci_unregister_driver((((&raw mut (cnss_pci_driver))) as *mut pci_driver));
    } // label: out
    return ret;
    0 as i32
}

// source line 9661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_deinit(mut plat_priv: *mut cnss_plat_data) {
    if cnss_driver_registered {
        pci_unregister_driver((((&raw mut (cnss_pci_driver))) as *mut pci_driver));
        cnss_driver_registered = ((0 as i32)) != 0;
    }
}

// source line 9675
unsafe extern "C" fn cnss_pci_rddm_image_invalid(mut rddm_image: *mut image_info) -> bool {
    if (((*(rddm_image)).entries) <= ((((1 as i32)) as u32))) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_rddm_image_invalid\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"Invalid RDDM image: entries=%d\n\0".as_ptr()) as *mut u8), (*(rddm_image)).entries);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 9698
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cnss_pci_collect_rddm_seg_info(mut pci_priv: *mut cnss_pci_data, mut rddm_entries: *mut u32, mut rddm_seg_len: *mut u32) -> *mut *mut u8 {
    let mut rddm_image: *mut image_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut image_info);
    let mut seg_array: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    let mut i: u32 = 0 as u32;
    if (!(!(pci_priv).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"PCI private data is NULL\n\0".as_ptr()) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    if (!(!((*(pci_priv)).mhi_ctrl).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"MHI controller is NULL\n\0".as_ptr()) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    rddm_image = (*((*(pci_priv)).mhi_ctrl)).rddm_image;
    if (!(!(rddm_image).is_null())) {
        cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"RDDM image is NULL\n\0".as_ptr()) as *mut u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    if cnss_pci_rddm_image_invalid(rddm_image) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    seg_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((8u64)).wrapping_mul((((((*(rddm_image)).entries).wrapping_sub((((1 as i32)) as u32)))) as u64))));
    {
    }
} else {
    _res = vzalloc_noprof((((8u64)).wrapping_mul((((((*(rddm_image)).entries).wrapping_sub((((1 as i32)) as u32)))) as u64))));
}
_res } }) as *mut *mut u8);
    if (!(!(seg_array).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(rddm_image)).entries).wrapping_sub((((1 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (!(!(((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).buf).is_null())) {
                cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((3 as i32)) as u32), (((3 as i32)) as u32), ((b"NULL buffer at segment %d\n\0".as_ptr()) as *mut u8), i);
                vfree(((seg_array) as *const core::ffi::c_void));
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
            }
            (*(seg_array).wrapping_offset((i) as isize)) = ((((*((*(rddm_image)).mhi_buf).wrapping_offset((i) as isize))).buf) as *mut u8);
        }
    }
    (*(rddm_entries)) = (((*(rddm_image)).entries).wrapping_sub((((1 as i32)) as u32)));
    (*(rddm_seg_len)) = (((*((*(pci_priv)).mhi_ctrl)).seg_len) as u32);
    cnss_debug_ipc_log_print(cnss_ipc_log_context, (if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 { ((b"irq\0".as_ptr()) as *mut u8) } else { (if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 { ((b"soft_irq\0".as_ptr()) as *mut u8) } else { (((&raw mut (*(get_current())).comm)) as *mut u8) }) }), ((b"cnss_pci_collect_rddm_seg_info\0".as_ptr()) as *const u8), (((6 as i32)) as u32), (((6 as i32)) as u32), ((b"Successfully collected %d RDDM segments, seg_len=%d\n\0".as_ptr()) as *mut u8), (*(rddm_entries)), (*(rddm_seg_len)));
    return seg_array;
}

