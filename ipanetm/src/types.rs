// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gsi_ver
pub const GSI_VER_ERR: u32 = 0 as u32;
pub const GSI_VER_1_0: u32 = 1 as u32;
pub const GSI_VER_1_2: u32 = 2 as u32;
pub const GSI_VER_1_3: u32 = 3 as u32;
pub const GSI_VER_2_0: u32 = 4 as u32;
pub const GSI_VER_2_2: u32 = 5 as u32;
pub const GSI_VER_2_5: u32 = 6 as u32;
pub const GSI_VER_2_7: u32 = 7 as u32;
pub const GSI_VER_2_9: u32 = 8 as u32;
pub const GSI_VER_2_11: u32 = 9 as u32;
pub const GSI_VER_3_0: u32 = 10 as u32;
pub const GSI_VER_5_2: u32 = 11 as u32;
pub const GSI_VER_5_5: u32 = 12 as u32;
pub const GSI_VER_6_0: u32 = 13 as u32;
pub const GSI_VER_MAX: u32 = 14 as u32;

// enum ipa3_hw_mode
pub const IPA_HW_MODE_NORMAL: u32 = 0 as u32;
pub const IPA_HW_MODE_VIRTUAL: u32 = 1 as u32;
pub const IPA_HW_MODE_PCIE: u32 = 2 as u32;
pub const IPA_HW_MODE_EMULATION: u32 = 3 as u32;
pub const IPA_HW_MODE_TEST: u32 = 4 as u32;

// enum ipa3_nat_mem_in
pub const IPA_NAT_MEM_IN_DDR: u32 = 0 as u32;
pub const IPA_NAT_MEM_IN_SRAM: u32 = 1 as u32;
pub const IPA_NAT_MEM_IN_MAX: u32 = 2 as u32;

// enum ipa3_platform_type
pub const IPA_PLAT_TYPE_MDM: u32 = 0 as u32;
pub const IPA_PLAT_TYPE_MSM: u32 = 1 as u32;
pub const IPA_PLAT_TYPE_APQ: u32 = 2 as u32;

// enum ipa3_sys_pipe_policy
pub const IPA_POLICY_INTR_MODE: u32 = 0 as u32;
pub const IPA_POLICY_NOINTR_MODE: u32 = 1 as u32;
pub const IPA_POLICY_INTR_POLL_MODE: u32 = 2 as u32;

// enum ipa_client_type
pub const IPA_CLIENT_HSIC1_PROD: u32 = 0 as u32;
pub const IPA_CLIENT_HSIC1_CONS: u32 = 1 as u32;
pub const IPA_CLIENT_HSIC2_PROD: u32 = 2 as u32;
pub const IPA_CLIENT_HSIC2_CONS: u32 = 3 as u32;
pub const IPA_CLIENT_HSIC3_PROD: u32 = 4 as u32;
pub const IPA_CLIENT_HSIC3_CONS: u32 = 5 as u32;
pub const IPA_CLIENT_HSIC4_PROD: u32 = 6 as u32;
pub const IPA_CLIENT_HSIC4_CONS: u32 = 7 as u32;
pub const IPA_CLIENT_HSIC5_PROD: u32 = 8 as u32;
pub const IPA_CLIENT_HSIC5_CONS: u32 = 9 as u32;
pub const IPA_CLIENT_WLAN1_PROD: u32 = 10 as u32;
pub const IPA_CLIENT_WLAN1_CONS: u32 = 11 as u32;
pub const IPA_CLIENT_A5_WLAN_AMPDU_PROD: u32 = 12 as u32;
pub const IPA_CLIENT_WLAN2_CONS: u32 = 13 as u32;
pub const IPA_CLIENT_WLAN3_PROD: u32 = 14 as u32;
pub const IPA_CLIENT_WLAN3_CONS: u32 = 15 as u32;
pub const IPA_CLIENT_WLAN4_CONS: u32 = 17 as u32;
pub const IPA_CLIENT_USB_PROD: u32 = 18 as u32;
pub const IPA_CLIENT_USB_CONS: u32 = 19 as u32;
pub const IPA_CLIENT_USB2_PROD: u32 = 20 as u32;
pub const IPA_CLIENT_USB2_CONS: u32 = 21 as u32;
pub const IPA_CLIENT_USB3_PROD: u32 = 22 as u32;
pub const IPA_CLIENT_USB3_CONS: u32 = 23 as u32;
pub const IPA_CLIENT_USB4_PROD: u32 = 24 as u32;
pub const IPA_CLIENT_USB4_CONS: u32 = 25 as u32;
pub const IPA_CLIENT_UC_USB_PROD: u32 = 26 as u32;
pub const IPA_CLIENT_USB_DPL_CONS: u32 = 27 as u32;
pub const IPA_CLIENT_A2_EMBEDDED_PROD: u32 = 28 as u32;
pub const IPA_CLIENT_A2_EMBEDDED_CONS: u32 = 29 as u32;
pub const IPA_CLIENT_A2_TETHERED_PROD: u32 = 30 as u32;
pub const IPA_CLIENT_A2_TETHERED_CONS: u32 = 31 as u32;
pub const IPA_CLIENT_APPS_LAN_PROD: u32 = 32 as u32;
pub const IPA_CLIENT_APPS_LAN_CONS: u32 = 33 as u32;
pub const IPA_CLIENT_APPS_WAN_PROD: u32 = 34 as u32;
pub const IPA_CLIENT_APPS_LAN_WAN_PROD: u32 = 34 as u32;
pub const IPA_CLIENT_APPS_WAN_CONS: u32 = 35 as u32;
pub const IPA_CLIENT_APPS_CMD_PROD: u32 = 36 as u32;
pub const IPA_CLIENT_A5_LAN_WAN_CONS: u32 = 37 as u32;
pub const IPA_CLIENT_ODU_PROD: u32 = 38 as u32;
pub const IPA_CLIENT_ODU_EMB_CONS: u32 = 39 as u32;
pub const IPA_CLIENT_ODU_TETH_CONS: u32 = 41 as u32;
pub const IPA_CLIENT_MHI_PROD: u32 = 42 as u32;
pub const IPA_CLIENT_MHI_CONS: u32 = 43 as u32;
pub const IPA_CLIENT_MEMCPY_DMA_SYNC_PROD: u32 = 44 as u32;
pub const IPA_CLIENT_MEMCPY_DMA_SYNC_CONS: u32 = 45 as u32;
pub const IPA_CLIENT_MEMCPY_DMA_ASYNC_PROD: u32 = 46 as u32;
pub const IPA_CLIENT_MEMCPY_DMA_ASYNC_CONS: u32 = 47 as u32;
pub const IPA_CLIENT_ETHERNET_PROD: u32 = 48 as u32;
pub const IPA_CLIENT_ETHERNET_CONS: u32 = 49 as u32;
pub const IPA_CLIENT_Q6_LAN_PROD: u32 = 50 as u32;
pub const IPA_CLIENT_Q6_LAN_CONS: u32 = 51 as u32;
pub const IPA_CLIENT_Q6_WAN_PROD: u32 = 52 as u32;
pub const IPA_CLIENT_Q6_WAN_CONS: u32 = 53 as u32;
pub const IPA_CLIENT_Q6_CMD_PROD: u32 = 54 as u32;
pub const IPA_CLIENT_Q6_DUN_CONS: u32 = 55 as u32;
pub const IPA_CLIENT_Q6_DECOMP_PROD: u32 = 56 as u32;
pub const IPA_CLIENT_Q6_DECOMP_CONS: u32 = 57 as u32;
pub const IPA_CLIENT_Q6_DECOMP2_PROD: u32 = 58 as u32;
pub const IPA_CLIENT_Q6_DECOMP2_CONS: u32 = 59 as u32;
pub const IPA_CLIENT_Q6_LTE_WIFI_AGGR_CONS: u32 = 61 as u32;
pub const IPA_CLIENT_TEST_PROD: u32 = 62 as u32;
pub const IPA_CLIENT_TEST_CONS: u32 = 63 as u32;
pub const IPA_CLIENT_TEST1_PROD: u32 = 64 as u32;
pub const IPA_CLIENT_TEST1_CONS: u32 = 65 as u32;
pub const IPA_CLIENT_TEST2_PROD: u32 = 66 as u32;
pub const IPA_CLIENT_TEST2_CONS: u32 = 67 as u32;
pub const IPA_CLIENT_TEST3_PROD: u32 = 68 as u32;
pub const IPA_CLIENT_TEST3_CONS: u32 = 69 as u32;
pub const IPA_CLIENT_TEST4_PROD: u32 = 70 as u32;
pub const IPA_CLIENT_TEST4_CONS: u32 = 71 as u32;
pub const IPA_CLIENT_DUMMY_CONS: u32 = 73 as u32;
pub const IPA_CLIENT_Q6_DL_NLO_DATA_PROD: u32 = 74 as u32;
pub const IPA_CLIENT_Q6_UL_NLO_DATA_CONS: u32 = 75 as u32;
pub const IPA_CLIENT_Q6_UL_NLO_ACK_CONS: u32 = 77 as u32;
pub const IPA_CLIENT_Q6_QBAP_STATUS_CONS: u32 = 79 as u32;
pub const IPA_CLIENT_MHI_DPL_CONS: u32 = 81 as u32;
pub const IPA_CLIENT_ODL_DPL_CONS: u32 = 83 as u32;
pub const IPA_CLIENT_Q6_AUDIO_DMA_MHI_PROD: u32 = 84 as u32;
pub const IPA_CLIENT_Q6_AUDIO_DMA_MHI_CONS: u32 = 85 as u32;
pub const IPA_CLIENT_WIGIG_PROD: u32 = 86 as u32;
pub const IPA_CLIENT_WIGIG1_CONS: u32 = 87 as u32;
pub const IPA_CLIENT_WIGIG2_CONS: u32 = 89 as u32;
pub const IPA_CLIENT_WIGIG3_CONS: u32 = 91 as u32;
pub const IPA_CLIENT_WIGIG4_CONS: u32 = 93 as u32;
pub const IPA_CLIENT_APPS_WAN_COAL_CONS: u32 = 95 as u32;
pub const IPA_CLIENT_MHI_PRIME_TETH_PROD: u32 = 96 as u32;
pub const IPA_CLIENT_MHI_PRIME_TETH_CONS: u32 = 97 as u32;
pub const IPA_CLIENT_MHI_PRIME_RMNET_PROD: u32 = 98 as u32;
pub const IPA_CLIENT_MHI_PRIME_RMNET_CONS: u32 = 99 as u32;
pub const IPA_CLIENT_MHI_PRIME_DPL_PROD: u32 = 100 as u32;
pub const IPA_CLIENT_MHI_COAL_CONS: u32 = 101 as u32;
pub const IPA_CLIENT_AQC_ETHERNET_PROD: u32 = 102 as u32;
pub const IPA_CLIENT_AQC_ETHERNET_CONS: u32 = 103 as u32;
pub const IPA_CLIENT_APPS_WAN_LOW_LAT_PROD: u32 = 104 as u32;
pub const IPA_CLIENT_APPS_WAN_LOW_LAT_CONS: u32 = 105 as u32;
pub const IPA_CLIENT_QDSS_PROD: u32 = 106 as u32;
pub const IPA_CLIENT_MHI_QDSS_CONS: u32 = 107 as u32;
pub const IPA_CLIENT_RTK_ETHERNET_PROD: u32 = 108 as u32;
pub const IPA_CLIENT_RTK_ETHERNET_CONS: u32 = 109 as u32;
pub const IPA_CLIENT_MHI_LOW_LAT_PROD: u32 = 110 as u32;
pub const IPA_CLIENT_MHI_LOW_LAT_CONS: u32 = 111 as u32;
pub const IPA_CLIENT_MHI2_PROD: u32 = 112 as u32;
pub const IPA_CLIENT_MHI2_CONS: u32 = 113 as u32;
pub const IPA_CLIENT_Q6_CV2X_PROD: u32 = 114 as u32;
pub const IPA_CLIENT_Q6_CV2X_CONS: u32 = 115 as u32;
pub const IPA_CLIENT_ETHERNET2_PROD: u32 = 116 as u32;
pub const IPA_CLIENT_ETHERNET2_CONS: u32 = 117 as u32;
pub const IPA_CLIENT_WLAN2_CONS1: u32 = 119 as u32;
pub const IPA_CLIENT_APPS_WAN_LOW_LAT_DATA_PROD: u32 = 120 as u32;
pub const IPA_CLIENT_APPS_WAN_LOW_LAT_DATA_CONS: u32 = 121 as u32;
pub const IPA_CLIENT_Q6_DL_NLO_LL_DATA_PROD: u32 = 122 as u32;
pub const IPA_CLIENT_TPUT_CONS: u32 = 125 as u32;
pub const IPA_CLIENT_APPS_LAN_COAL_CONS: u32 = 127 as u32;
pub const IPA_CLIENT_IPSEC_DECAP_PROD: u32 = 128 as u32;
pub const IPA_CLIENT_IPSEC_DECAP_RECOVERABLE_ERR_CONS: u32 = 129 as u32;
pub const IPA_CLIENT_IPSEC_ENCAP_PROD: u32 = 130 as u32;
pub const IPA_CLIENT_IPSEC_DECAP_NON_RECOVERABLE_ERR_CONS: u32 = 131 as u32;
pub const IPA_CLIENT_Q6_DL_NLO_DATA_XLAT_PROD: u32 = 132 as u32;
pub const IPA_CLIENT_IPSEC_ENCAP_ERR_CONS: u32 = 133 as u32;

// enum ipa_dp_evt_type
pub const IPA_RECEIVE: u32 = 0 as u32;
pub const IPA_WRITE_DONE: u32 = 1 as u32;

// enum ipa_fw_load_state
pub const IPA_FW_LOAD_STATE_INIT: u32 = 0 as u32;
pub const IPA_FW_LOAD_STATE_FWFILE_READY: u32 = 1 as u32;
pub const IPA_FW_LOAD_STATE_SMMU_DONE: u32 = 2 as u32;
pub const IPA_FW_LOAD_STATE_LOAD_READY: u32 = 3 as u32;
pub const IPA_FW_LOAD_STATE_LOADED: u32 = 4 as u32;

// enum ipa_holb_client_state
pub const IPA_HOLB_INIT: u32 = 0 as u32;
pub const IPA_HOLB_ADD_PENDING: u32 = 1 as u32;
pub const IPA_HOLB_ADD: u32 = 2 as u32;
pub const IPA_HOLB_DEL: u32 = 3 as u32;

// enum ipa_hw_type
pub const IPA_HW_None: u32 = 0 as u32;
pub const IPA_HW_v1_0: u32 = 1 as u32;
pub const IPA_HW_v1_1: u32 = 2 as u32;
pub const IPA_HW_v2_0: u32 = 3 as u32;
pub const IPA_HW_v2_1: u32 = 4 as u32;
pub const IPA_HW_v2_5: u32 = 5 as u32;
pub const IPA_HW_v2_6: u32 = 5 as u32;
pub const IPA_HW_v2_6L: u32 = 6 as u32;
pub const IPA_HW_v3_0: u32 = 10 as u32;
pub const IPA_HW_v3_1: u32 = 11 as u32;
pub const IPA_HW_v3_5: u32 = 12 as u32;
pub const IPA_HW_v3_5_1: u32 = 13 as u32;
pub const IPA_HW_v4_0: u32 = 14 as u32;
pub const IPA_HW_v4_1: u32 = 15 as u32;
pub const IPA_HW_v4_2: u32 = 16 as u32;
pub const IPA_HW_v4_5: u32 = 17 as u32;
pub const IPA_HW_v4_7: u32 = 18 as u32;
pub const IPA_HW_v4_9: u32 = 19 as u32;
pub const IPA_HW_v4_11: u32 = 20 as u32;
pub const IPA_HW_v5_0: u32 = 21 as u32;
pub const IPA_HW_v5_1: u32 = 22 as u32;
pub const IPA_HW_v5_2: u32 = 23 as u32;
pub const IPA_HW_v5_5: u32 = 24 as u32;
pub const IPA_HW_v6_0: u32 = 25 as u32;

// enum ipa_ip_type
pub const IPA_IP_v4: u32 = 0 as u32;
pub const IPA_IP_v6: u32 = 1 as u32;
pub const IPA_IP_MAX: u32 = 2 as u32;

// enum ipa_wdi_meter_evt_type
pub const IPA_GET_WDI_SAP_STATS: u32 = 0 as u32;
pub const IPA_SET_WIFI_QUOTA: u32 = 1 as u32;
pub const IPA_INFORM_WLAN_BW: u32 = 2 as u32;

// enum ipacm_client_enum
pub const IPACM_CLIENT_USB: u32 = 1 as u32;
pub const IPACM_CLIENT_WLAN: u32 = 2 as u32;
pub const IPACM_CLIENT_MAX: u32 = 3 as u32;

// enum ipahal_pkt_status_exception
pub const IPAHAL_PKT_STATUS_EXCEPTION_NONE: u32 = 0 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_DEAGGR: u32 = 1 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_IPTYPE: u32 = 2 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_PACKET_LENGTH: u32 = 3 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_PACKET_THRESHOLD: u32 = 4 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_TTL: u32 = 5 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_FRAG_RULE_MISS: u32 = 6 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_SW_FILT: u32 = 7 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_NAT: u32 = 8 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_IPV6CT: u32 = 9 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_UCP: u32 = 10 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_INVALID_PIPE: u32 = 11 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_RQOS: u32 = 12 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_HDRI: u32 = 13 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_CSUM: u32 = 14 as u32;
pub const IPAHAL_PKT_STATUS_EXCEPTION_MAX: u32 = 15 as u32;

// enum ipahal_pkt_status_nat_type
pub const IPAHAL_PKT_STATUS_NAT_NONE: u32 = 0 as u32;
pub const IPAHAL_PKT_STATUS_NAT_SRC: u32 = 1 as u32;
pub const IPAHAL_PKT_STATUS_NAT_DST: u32 = 2 as u32;

// enum ipahal_pkt_status_opcode
pub const IPAHAL_PKT_STATUS_OPCODE_PACKET: u32 = 0 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_NEW_FRAG_RULE: u32 = 1 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_DROPPED_PACKET: u32 = 2 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_SUSPENDED_PACKET: u32 = 3 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_LOG: u32 = 4 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_DCMP: u32 = 5 as u32;
pub const IPAHAL_PKT_STATUS_OPCODE_PACKET_2ND_PASS: u32 = 6 as u32;

// module-local | clang sizeof=36 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct Ipa3HwEventInfoData_t {
    pub baseAddrOffset: u32, // offset=0
    pub featureInfo: [Ipa3HwFeatureInfoData_t; 8], // offset=4
}
unsafe impl Sync for Ipa3HwEventInfoData_t {}
const _: [(); 36] = [(); core::mem::size_of::<Ipa3HwEventInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<Ipa3HwEventInfoData_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(Ipa3HwEventInfoData_t, baseAddrOffset)];
const _: [(); 4] = [(); core::mem::offset_of!(Ipa3HwEventInfoData_t, featureInfo)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union Ipa3HwFeatureInfoData_t {
    pub params: IpaHwFeatureInfoParams_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for Ipa3HwFeatureInfoData_t {}
impl Ipa3HwFeatureInfoData_t {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_raw32b(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_raw32b(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_raw32b(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
}
const _: [(); 4] = [(); core::mem::size_of::<Ipa3HwFeatureInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<Ipa3HwFeatureInfoData_t>()];

// module-local | clang sizeof=224 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct Ipa3HwStatsNTNInfoData_t {
    pub rx_ch_stats: [NTN3RxInfoData_t; 2], // offset=0
    pub tx_ch_stats: [NTN3TxInfoData_t; 2], // offset=112
}
unsafe impl Sync for Ipa3HwStatsNTNInfoData_t {}
const _: [(); 224] = [(); core::mem::size_of::<Ipa3HwStatsNTNInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<Ipa3HwStatsNTNInfoData_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(Ipa3HwStatsNTNInfoData_t, rx_ch_stats)];
const _: [(); 112] = [(); core::mem::offset_of!(Ipa3HwStatsNTNInfoData_t, tx_ch_stats)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwBamStats_t {
    _pad_0: [u8; 20],
}
unsafe impl Sync for IpaHwBamStats_t {}
const _: [(); 20] = [(); core::mem::size_of::<IpaHwBamStats_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwBamStats_t>()];

// module-local | clang sizeof=80 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwEventLogInfoData_t {
    pub protocolMask: u32, // offset=0
    pub circBuffBaseAddrOffset: u32, // offset=4
    pub statsInfo: Ipa3HwEventInfoData_t, // offset=8
    pub configInfo: Ipa3HwEventInfoData_t, // offset=44
}
unsafe impl Sync for IpaHwEventLogInfoData_t {}
const _: [(); 80] = [(); core::mem::size_of::<IpaHwEventLogInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwEventLogInfoData_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(IpaHwEventLogInfoData_t, protocolMask)];
const _: [(); 4] = [(); core::mem::offset_of!(IpaHwEventLogInfoData_t, circBuffBaseAddrOffset)];
const _: [(); 8] = [(); core::mem::offset_of!(IpaHwEventLogInfoData_t, statsInfo)];
const _: [(); 44] = [(); core::mem::offset_of!(IpaHwEventLogInfoData_t, configInfo)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwFeatureInfoParams_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for IpaHwFeatureInfoParams_t {}
impl IpaHwFeatureInfoParams_t {
    #[inline(always)]
    pub const unsafe fn __bf_get_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<IpaHwFeatureInfoParams_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwFeatureInfoParams_t>()];

// kernel-abi | clang sizeof=14 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwOffloadStatsAllocCmdData_t {
    _pad_0: [u8; 14],
}
unsafe impl Sync for IpaHwOffloadStatsAllocCmdData_t {}
const _: [(); 14] = [(); core::mem::size_of::<IpaHwOffloadStatsAllocCmdData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwOffloadStatsAllocCmdData_t>()];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwRingStats_t {
    _pad_0: [u8; 20],
}
unsafe impl Sync for IpaHwRingStats_t {}
const _: [(); 20] = [(); core::mem::size_of::<IpaHwRingStats_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwRingStats_t>()];

// module-local | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwSharedMemCommonMapping_t {
    pub cmdOp: u8, // offset=0
    pub reserved_01: u8, // offset=1
    pub reserved_03_02: u16, // offset=2
    pub cmdParams: u32, // offset=4
    pub cmdParams_hi: u32, // offset=8
    pub responseOp: u8, // offset=12
    pub reserved_0D: u8, // offset=13
    pub reserved_0F_0E: u16, // offset=14
    pub responseParams: u32, // offset=16
    pub eventOp: u8, // offset=20
    pub reserved_15: u8, // offset=21
    pub reserved_17_16: u16, // offset=22
    pub eventParams: u32, // offset=24
    pub firstErrorAddress: u32, // offset=28
    pub hwState: u8, // offset=32
    pub warningCounter: u8, // offset=33
    pub reserved_23_22: u16, // offset=34
    pub interfaceVersionCommon: u16, // offset=36
    pub reserved_27_26: u16, // offset=38
    pub responseParams_1: u32, // offset=40
}
unsafe impl Sync for IpaHwSharedMemCommonMapping_t {}
const _: [(); 44] = [(); core::mem::size_of::<IpaHwSharedMemCommonMapping_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwSharedMemCommonMapping_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, cmdOp)];
const _: [(); 1] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_01)];
const _: [(); 2] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_03_02)];
const _: [(); 4] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, cmdParams)];
const _: [(); 8] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, cmdParams_hi)];
const _: [(); 12] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, responseOp)];
const _: [(); 13] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_0D)];
const _: [(); 14] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_0F_0E)];
const _: [(); 16] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, responseParams)];
const _: [(); 20] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, eventOp)];
const _: [(); 21] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_15)];
const _: [(); 22] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_17_16)];
const _: [(); 24] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, eventParams)];
const _: [(); 28] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, firstErrorAddress)];
const _: [(); 32] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, hwState)];
const _: [(); 33] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, warningCounter)];
const _: [(); 34] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_23_22)];
const _: [(); 36] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, interfaceVersionCommon)];
const _: [(); 38] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, reserved_27_26)];
const _: [(); 40] = [(); core::mem::offset_of!(IpaHwSharedMemCommonMapping_t, responseParams_1)];

// kernel-abi | clang sizeof=164 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct IpaHwStatsWDIInfoData_t {
    _pad_0: [u8; 164],
}
unsafe impl Sync for IpaHwStatsWDIInfoData_t {}
const _: [(); 164] = [(); core::mem::size_of::<IpaHwStatsWDIInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<IpaHwStatsWDIInfoData_t>()];

// module-local | clang sizeof=56 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct NTN3RxInfoData_t {
    pub num_pkts_processed: u32, // offset=0
    pub ring_stats: IpaHwRingStats_t, // offset=4
    pub gsi_stats: IpaHwBamStats_t, // offset=24
    pub num_db: u32, // offset=44
    pub num_qmb_int_handled: u32, // offset=48
    pub ipa_pipe_number: u32, // offset=52
}
unsafe impl Sync for NTN3RxInfoData_t {}
const _: [(); 56] = [(); core::mem::size_of::<NTN3RxInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<NTN3RxInfoData_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(NTN3RxInfoData_t, num_pkts_processed)];
const _: [(); 4] = [(); core::mem::offset_of!(NTN3RxInfoData_t, ring_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(NTN3RxInfoData_t, gsi_stats)];
const _: [(); 44] = [(); core::mem::offset_of!(NTN3RxInfoData_t, num_db)];
const _: [(); 48] = [(); core::mem::offset_of!(NTN3RxInfoData_t, num_qmb_int_handled)];
const _: [(); 52] = [(); core::mem::offset_of!(NTN3RxInfoData_t, ipa_pipe_number)];

// module-local | clang sizeof=56 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct NTN3TxInfoData_t {
    pub num_pkts_processed: u32, // offset=0
    pub ring_stats: IpaHwRingStats_t, // offset=4
    pub gsi_stats: IpaHwBamStats_t, // offset=24
    pub num_db: u32, // offset=44
    pub num_qmb_int_handled: u32, // offset=48
    pub ipa_pipe_number: u32, // offset=52
}
unsafe impl Sync for NTN3TxInfoData_t {}
const _: [(); 56] = [(); core::mem::size_of::<NTN3TxInfoData_t>()];
const _: [(); 1] = [(); core::mem::align_of::<NTN3TxInfoData_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(NTN3TxInfoData_t, num_pkts_processed)];
const _: [(); 4] = [(); core::mem::offset_of!(NTN3TxInfoData_t, ring_stats)];
const _: [(); 24] = [(); core::mem::offset_of!(NTN3TxInfoData_t, gsi_stats)];
const _: [(); 44] = [(); core::mem::offset_of!(NTN3TxInfoData_t, num_db)];
const _: [(); 48] = [(); core::mem::offset_of!(NTN3TxInfoData_t, num_qmb_int_handled)];
const _: [(); 52] = [(); core::mem::offset_of!(NTN3TxInfoData_t, ipa_pipe_number)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct atomic_t {
    _pad_0: [u8; 4],
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 104],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct delayed_work {
    _pad_0: [u8; 88],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gsi_chan_xfer_notify {
    _pad_0: [u8; 24],
}
unsafe impl Sync for gsi_chan_xfer_notify {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_chan_xfer_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_xfer_notify>()];

// kernel-abi | clang sizeof=24 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_channel_scratch {
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for gsi_channel_scratch {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_channel_scratch>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hlist_head {
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_head {}
const _: [(); 8] = [(); core::mem::size_of::<hlist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_head>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct hrtimer {
    _pad_0: [u8; 80],
}
unsafe impl Sync for hrtimer {}
const _: [(); 80] = [(); core::mem::size_of::<hrtimer>()];
const _: [(); 8] = [(); core::mem::align_of::<hrtimer>()];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct idr {
    _pad_0: [u8; 24],
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_active_clients {
    pub mutex: mutex, // offset=0
    pub cnt: atomic_t, // offset=24
    pub bus_vote_idx: i32, // offset=28
}
unsafe impl Sync for ipa3_active_clients {}
const _: [(); 32] = [(); core::mem::size_of::<ipa3_active_clients>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_active_clients>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_active_clients, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_active_clients, cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(ipa3_active_clients, bus_vote_idx)];

// module-local | clang sizeof=1384 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_active_clients_log_ctx {
    pub lock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub log_buffer: [*mut u8; 120], // offset=8
    pub log_head: i32, // offset=968
    pub log_tail: i32, // offset=972
    pub log_rdy: bool, // offset=976
    _pad_1: [u8; 7],
    pub htable: [hlist_head; 50], // offset=984
}
unsafe impl Sync for ipa3_active_clients_log_ctx {}
const _: [(); 1384] = [(); core::mem::size_of::<ipa3_active_clients_log_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_active_clients_log_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, lock)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, log_buffer)];
const _: [(); 968] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, log_head)];
const _: [(); 972] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, log_tail)];
const _: [(); 976] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, log_rdy)];
const _: [(); 984] = [(); core::mem::offset_of!(ipa3_active_clients_log_ctx, htable)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_app_clock_vote {
    pub mutex: mutex, // offset=0
    pub cnt: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa3_app_clock_vote {}
const _: [(); 32] = [(); core::mem::size_of::<ipa3_app_clock_vote>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_app_clock_vote>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_app_clock_vote, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_app_clock_vote, cnt)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_aqc_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_aqc_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_aqc_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_aqc_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_aqc_ctx, dbg_stats)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_cache_recycle_stats {
    pub pkt_allocd: u64, // offset=0
    pub pkt_found: u64, // offset=8
    pub tot_pkt_replenished: u64, // offset=16
}
unsafe impl Sync for ipa3_cache_recycle_stats {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_cache_recycle_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_cache_recycle_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_cache_recycle_stats, pkt_allocd)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_cache_recycle_stats, pkt_found)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_cache_recycle_stats, tot_pkt_replenished)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_char_device_context {
    pub class: *mut class, // offset=0
    pub dev_num: u32, // offset=8
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=16
    pub cdev: cdev, // offset=24
}
unsafe impl Sync for ipa3_char_device_context {}
const _: [(); 128] = [(); core::mem::size_of::<ipa3_char_device_context>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_char_device_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_char_device_context, class)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_char_device_context, dev_num)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_char_device_context, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_char_device_context, cdev)];

// module-local | clang sizeof=49448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_context {
    pub coal_stopped: bool, // offset=0
    _pad_0: [u8; 7],
    pub cdev: ipa3_char_device_context, // offset=8
    pub ep: [ipa3_ep_context; 36], // offset=136
    pub skip_ep_cfg_shadow: [bool; 36], // offset=17416
    _pad_1: [u8; 4],
    pub ep_flt_bitmap: u64, // offset=17456
    pub ep_flt_num: u32, // offset=17464
    pub resume_on_connect: [bool; 134], // offset=17468
    _pad_2: [u8; 6],
    pub flt_tbl: [[ipa3_flt_tbl; 2]; 36], // offset=17608
    pub flt_rule_ids: [idr; 2], // offset=28552
    pub mmio: *mut core::ffi::c_void, // offset=28600
    pub ipa_wrapper_base: u32, // offset=28608
    pub ipa_wrapper_size: u32, // offset=28612
    pub ipa_cfg_offset: u32, // offset=28616
    pub set_evict_reg: bool, // offset=28620
    _pad_3: [u8; 3],
    pub hdr_tbl: [ipa3_hdr_tbl; 2], // offset=28624
    pub hdr_proc_ctx_tbl: ipa3_hdr_proc_ctx_tbl, // offset=29056
    pub rt_tbl_set: [ipa3_rt_tbl_set; 2], // offset=29152
    pub reap_rt_tbl_set: [ipa3_rt_tbl_set; 2], // offset=29248
    pub flt_rule_cache: *mut kmem_cache, // offset=29344
    pub rt_rule_cache: *mut kmem_cache, // offset=29352
    pub hdr_cache: *mut kmem_cache, // offset=29360
    pub hdr_offset_cache: *mut kmem_cache, // offset=29368
    pub fnr_stats_cache: *mut kmem_cache, // offset=29376
    pub hdr_proc_ctx_cache: *mut kmem_cache, // offset=29384
    pub hdr_proc_ctx_offset_cache: *mut kmem_cache, // offset=29392
    pub rt_tbl_cache: *mut kmem_cache, // offset=29400
    pub tx_pkt_wrapper_cache: *mut kmem_cache, // offset=29408
    pub rx_pkt_wrapper_cache: *mut kmem_cache, // offset=29416
    pub rt_idx_bitmap: [u64; 2], // offset=29424
    pub lock: mutex, // offset=29440
    pub smem_sz: u16, // offset=29464
    pub smem_restricted_bytes: u16, // offset=29466
    pub smem_reqd_sz: u16, // offset=29468
    _pad_4: [u8; 2],
    pub nat_mem: ipa3_nat_mem, // offset=29472
    pub ipv6ct_mem: ipa3_ipv6ct_mem, // offset=29968
    pub excp_hdr_hdl: u32, // offset=30216
    pub dflt_v4_rt_rule_hdl: u32, // offset=30220
    pub dflt_v6_rt_rule_hdl: u32, // offset=30224
    pub aggregation_type: u32, // offset=30228
    pub aggregation_byte_limit: u32, // offset=30232
    pub aggregation_time_limit: u32, // offset=30236
    pub hdr_proc_ctx_tbl_lcl: bool, // offset=30240
    _pad_5: [u8; 7],
    pub hdr_sys_mem: ipa_mem_buffer, // offset=30248
    pub hdr_proc_ctx_mem: ipa_mem_buffer, // offset=30272
    pub rt_tbl_hash_lcl: [bool; 2], // offset=30296
    pub rt_tbl_nhash_lcl: [bool; 2], // offset=30298
    pub flt_tbl_hash_lcl: [bool; 2], // offset=30300
    pub flt_tbl_nhash_lcl: [bool; 2], // offset=30302
    pub flt_tbl_nhash_lcl_list: [list_head; 2], // offset=30304
    pub ipa3_active_clients: ipa3_active_clients, // offset=30336
    pub ipa3_active_clients_logging: ipa3_active_clients_log_ctx, // offset=30368
    pub power_mgmt_wq: *mut workqueue_struct, // offset=31752
    pub transport_power_mgmt_wq: *mut workqueue_struct, // offset=31760
    pub tag_process_before_gating: bool, // offset=31768
    _pad_6: [u8; 7],
    pub transport_pm: ipa3_transport_pm, // offset=31776
    pub gsi_evt_comm_hdl: u64, // offset=31808
    pub gsi_evt_comm_ring_rem: u32, // offset=31816
    pub clnt_hdl_cmd: u32, // offset=31820
    pub clnt_hdl_data_in: u32, // offset=31824
    pub clnt_hdl_data_out: u32, // offset=31828
    pub disconnect_lock: spinlock, // offset=31832
    pub a5_pipe_index: u8, // offset=31836
    _pad_7: [u8; 3],
    pub intf_list: list_head, // offset=31840
    pub msg_list: list_head, // offset=31856
    pub pull_msg_list: list_head, // offset=31872
    pub msg_lock: mutex, // offset=31888
    pub msg_wlan_client_list: list_head, // offset=31912
    pub msg_wlan_client_lock: mutex, // offset=31928
    pub msg_waitq: wait_queue_head, // offset=31952
    pub ipa_hw_type: u32, // offset=31976
    pub hw_type_index: u8, // offset=31980
    _pad_8: [u8; 3],
    pub ipa3_hw_mode: u32, // offset=31984
    pub gsi_ver: u32, // offset=31988
    pub platform_type: u32, // offset=31992
    pub ipa_config_is_mhi: bool, // offset=31996
    pub use_ipa_teth_bridge: bool, // offset=31997
    pub modem_cfg_emb_pipe_flt: bool, // offset=31998
    pub ipa_wdi2: bool, // offset=31999
    pub ipa_config_is_auto: bool, // offset=32000
    pub ipa_wdi2_over_gsi: bool, // offset=32001
    pub ipa_wdi3_over_gsi: bool, // offset=32002
    pub ipa_wdi_opt_dpath: bool, // offset=32003
    pub ipa_endp_delay_wa: bool, // offset=32004
    pub lan_coal_enable: bool, // offset=32005
    pub ipa_fltrt_not_hashable: bool, // offset=32006
    pub use_xbl_boot: bool, // offset=32007
    pub use_64_bit_dma_mask: bool, // offset=32008
    _pad_9: [u8; 7],
    pub stats: ipa3_stats, // offset=32016
    pub smem_pipe_mem: *mut core::ffi::c_void, // offset=33856
    pub logbuf: *mut core::ffi::c_void, // offset=33864
    pub logbuf_low: *mut core::ffi::c_void, // offset=33872
    pub logbuf_clk: *mut core::ffi::c_void, // offset=33880
    pub ctrl: *mut ipa3_controller, // offset=33888
    pub ipa_idr: idr, // offset=33896
    pub master_pdev: *mut platform_device, // offset=33920
    pub pdev: *mut device, // offset=33928
    pub uc_pdev: *mut device, // offset=33936
    pub idr_lock: spinlock, // offset=33944
    pub enable_clock_scaling: u32, // offset=33948
    pub enable_napi_chain: u32, // offset=33952
    pub curr_ipa_clk_rate: u32, // offset=33956
    pub q6_proxy_clk_vote_valid: bool, // offset=33960
    _pad_10: [u8; 7],
    pub q6_proxy_clk_vote_mutex: mutex, // offset=33968
    pub q6_proxy_clk_vote_cnt: u32, // offset=33992
    pub ipa_num_pipes: u32, // offset=33996
    pub pkt_init_imm: [u64; 36], // offset=34000
    pub pkt_init_imm_opcode: u32, // offset=34288
    _pad_11: [u8; 4],
    pub wc_memb: ipa3_wlan_comm_memb, // offset=34296
    pub uc_ctx: ipa3_uc_ctx, // offset=34344
    pub uc_wdi_ctx: ipa3_uc_wdi_ctx, // offset=42784
    pub uc_ntn_ctx: ipa3_uc_ntn_ctx, // offset=42824
    pub uc_wigig_ctx: ipa3_uc_wigig_ctx, // offset=42872
    pub wan_rx_ring_size: u32, // offset=42896
    pub lan_rx_ring_size: u32, // offset=42900
    pub skip_uc_pipe_reset: bool, // offset=42904
    _pad_12: [u8; 3],
    pub mpm_ring_size_dl: i32, // offset=42908
    pub mpm_ring_size_dl_cache: i32, // offset=42912
    pub mpm_ring_size_ul_cache: i32, // offset=42916
    pub mpm_ring_size_ul: i32, // offset=42920
    pub mpm_teth_aggr_size: i32, // offset=42924
    pub mpm_uc_thresh: i32, // offset=42928
    _pad_13: [u8; 4],
    pub gsi_dev_hdl: u64, // offset=42936
    pub ee: u32, // offset=42944
    pub apply_rg10_wa: bool, // offset=42948
    pub gsi_ch20_wa: bool, // offset=42949
    pub s1_bypass_arr: [bool; 7], // offset=42950
    _pad_14: [u8; 3],
    pub wdi_map_cnt: u32, // offset=42960
    _pad_15: [u8; 4],
    pub w_lock: *mut wakeup_source, // offset=42968
    pub wakelock_ref_cnt: ipa3_wakelock_ref_cnt, // offset=42976
    pub ipa_client_apps_wan_cons_agg_gro: bool, // offset=42984
    _pad_16: [u8; 3],
    pub ipacm_client: [ipa3cm_client_info; 36], // offset=42988
    pub tethered_flow_control: bool, // offset=43276
    pub ipa_initialization_complete: bool, // offset=43277
    _pad_17: [u8; 2],
    pub ipa_ready_cb_list: list_head, // offset=43280
    pub init_completion_obj: completion, // offset=43296
    pub uc_loaded_completion_obj: completion, // offset=43328
    pub smp2p_info: ipa3_smp2p_info, // offset=43360
    pub mhi_evid_limits: [u32; 2], // offset=43384
    pub ipa_tz_unlock_reg_num: u32, // offset=43392
    _pad_18: [u8; 4],
    pub ipa_tz_unlock_reg: *mut ipa_tz_unlock_reg_info, // offset=43400
    pub dma_task_info: ipa_dma_task_info, // offset=43408
    pub hw_stats: *mut ipa_hw_stats, // offset=43440
    pub flt_rt_counters: ipa_flt_rt_counter, // offset=43448
    pub ipa_cne_evt_req_cache: [ipa_cne_evt; 10], // offset=43608
    pub num_ipa_cne_evt_req: i32, // offset=44528
    _pad_19: [u8; 4],
    pub ipa_cne_evt_lock: mutex, // offset=44536
    pub vlan_mode_iface: [bool; 5], // offset=44560
    pub wdi_over_pcie: bool, // offset=44565
    _pad_20: [u8; 2],
    pub entire_ipa_block_size: u32, // offset=44568
    pub do_register_collection_on_crash: bool, // offset=44572
    pub do_testbus_collection_on_crash: bool, // offset=44573
    pub do_non_tn_collection_on_crash: bool, // offset=44574
    pub do_ram_collection_on_crash: bool, // offset=44575
    pub secure_debug_check_action: u32, // offset=44576
    pub sd_state: u32, // offset=44580
    pub reg_collection_base: *mut core::ffi::c_void, // offset=44584
    pub wdi2_ctx: ipa3_wdi2_ctx, // offset=44592
    pub pc_mbox: ipa3_pc_mbox_data, // offset=44672
    pub wdi3_ctx: ipa3_wdi3_ctx, // offset=44736
    pub usb_ctx: ipa3_usb_ctx, // offset=44752
    pub mhip_ctx: ipa3_mhip_ctx, // offset=44768
    pub aqc_ctx: ipa3_aqc_ctx, // offset=44784
    pub rtk_ctx: ipa3_rtk_ctx, // offset=44800
    pub ntn_ctx: ipa3_ntn_ctx, // offset=44816
    pub ipa_clk_vote: atomic_t, // offset=44832
    pub gsi_status: bool, // offset=44836
    _pad_21: [u8; 3],
    pub client_lock_unlock: [Option<unsafe extern "C" fn(bool) -> i32>; 2], // offset=44840
    pub fw_load_data: ipa_fw_load_data, // offset=44856
    pub get_teth_port_state: [Option<unsafe extern "C" fn() -> bool>; 2], // offset=44888
    pub is_ssr: atomic_t, // offset=44904
    pub deepsleep: bool, // offset=44908
    _pad_22: [u8; 3],
    pub subsystem_get_retval: *mut core::ffi::c_void, // offset=44912
    pub gsi_info: [IpaHwOffloadStatsAllocCmdData_t; 11], // offset=44920
    pub ipa_wan_skb_page: bool, // offset=45074
    pub fnr_info: ipacm_fnr_info, // offset=45075
    pub lan_rx_napi_enable: bool, // offset=45078
    pub tx_napi_enable: bool, // offset=45079
    pub tx_poll: bool, // offset=45080
    _pad_23: [u8; 7],
    pub generic_ndev: *mut net_device, // offset=45088
    pub napi_lan_rx: napi_struct, // offset=45096
    pub icc_num_cases: u32, // offset=45608
    pub icc_num_paths: u32, // offset=45612
    pub icc_clk: [[[u32; 2]; 4]; 5], // offset=45616
    pub coal_cmd_pyld: [*mut ipahal_imm_cmd_pyld; 3], // offset=45776
    pub ulso_wa_cmd: ipa_mem_buffer, // offset=45800
    pub tx_wrapper_cache_max_size: u32, // offset=45824
    pub ipa_gen_rx_cmn_page_pool_sz_factor: u32, // offset=45828
    pub ipa_gen_rx_cmn_temp_pool_sz_factor: u32, // offset=45832
    pub ipa_gen_rx_ll_pool_sz_factor: u32, // offset=45836
    pub ipa_temp_pool_capacity: atomic_t, // offset=45840
    _pad_24: [u8; 4],
    pub app_clock_vote: ipa3_app_clock_vote, // offset=45848
    pub clients_registered: bool, // offset=45880
    pub ipa_gpi_event_rp_ddr: bool, // offset=45881
    pub rmnet_ctl_enable: bool, // offset=45882
    pub rmnet_ll_enable: bool, // offset=45883
    _pad_25: [u8; 4],
    pub gsi_fw_file_name: *mut u8, // offset=45888
    pub uc_fw_file_name: *mut u8, // offset=45896
    pub eth_info: [[ipa3_eth_info; 2]; 6], // offset=45904
    pub ipa_wan_aggr_pkt_cnt: u32, // offset=47152
    pub ipa_mhi_proxy: bool, // offset=47156
    _pad_26: [u8; 3],
    pub num_smmu_cb_probed: u32, // offset=47160
    pub max_num_smmu_cb: u32, // offset=47164
    pub ipa_wdi3_2g_holb_timeout: u32, // offset=47168
    pub ipa_wdi3_5g_holb_timeout: u32, // offset=47172
    pub is_wdi3_tx1_needed: bool, // offset=47176
    pub ipa_endp_delay_wa_v2: bool, // offset=47177
    _pad_27: [u8; 2],
    pub pkt_init_ex_imm_opcode: u32, // offset=47180
    pub pkt_init_mem: ipa_mem_buffer, // offset=47184
    pub pkt_init_ex_mem: ipa_mem_buffer, // offset=47208
    pub pkt_init_ex_imm: [ipa_mem_buffer; 37], // offset=47232
    pub is_modem_up: bool, // offset=48120
    pub ulso_supported: bool, // offset=48121
    pub ulso_ip_id_min: u16, // offset=48122
    pub ulso_ip_id_max: u16, // offset=48124
    pub use_pm_wrapper: bool, // offset=48126
    pub page_poll_threshold: u8, // offset=48127
    pub wan_common_page_pool: bool, // offset=48128
    pub use_tput_est_ep: bool, // offset=48129
    _pad_28: [u8; 2],
    pub eogre_cache: ipa_ioc_eogre_info, // offset=48132
    pub eogre_enabled: bool, // offset=48264
    pub is_device_crashed: bool, // offset=48265
    pub ulso_wa: bool, // offset=48266
    _pad_29: [u8; 5],
    pub gsi_msi_addr: u64, // offset=48272
    pub notifier_lock: spinlock, // offset=48280
    _pad_30: [u8; 4],
    pub ipa_rmnet_notifier_list_internal: *mut raw_notifier_head, // offset=48288
    pub notifier_block_list_head: list_head, // offset=48296
    pub ipa_rmnet_notifier_enabled: bool, // offset=48312
    pub buff_above_thresh_for_def_pipe_notified: bool, // offset=48313
    pub buff_above_thresh_for_coal_pipe_notified: bool, // offset=48314
    pub buff_above_thresh_for_ll_pipe_notified: bool, // offset=48315
    pub buff_below_thresh_for_def_pipe_notified: bool, // offset=48316
    pub buff_below_thresh_for_coal_pipe_notified: bool, // offset=48317
    pub buff_below_thresh_for_ll_pipe_notified: bool, // offset=48318
    pub free_page_task_scheduled: bool, // offset=48319
    pub mhi_ctrl_state: u8, // offset=48320
    _pad_31: [u8; 7],
    pub uc_act_tbl: ipa_mem_buffer, // offset=48328
    pub uc_act_tbl_valid: bool, // offset=48352
    _pad_32: [u8; 7],
    pub act_tbl_lock: mutex, // offset=48360
    pub uc_act_tbl_total: i32, // offset=48384
    pub uc_act_tbl_next_index: i32, // offset=48388
    pub ipa_pil_load: i32, // offset=48392
    pub ipa_max_napi_sort_page_thrshld: u32, // offset=48396
    pub page_wq_reschd_time: u32, // offset=48400
    pub coal_ipv4_id_ignore: bool, // offset=48404
    _pad_33: [u8; 3],
    pub minidump_list_head: list_head, // offset=48408
    pub per_stats_smem_pa: u64, // offset=48424
    pub per_stats_smem_va: *mut core::ffi::c_void, // offset=48432
    pub ipa_smem_size: u32, // offset=48440
    pub is_dual_pine_config: bool, // offset=48444
    _pad_34: [u8; 3],
    pub collect_recycle_stats_wq: *mut workqueue_struct, // offset=48448
    pub recycle_stats: ipa_lnx_pipe_page_recycling_stats, // offset=48456
    pub prev_coal_recycle_stats: ipa3_page_recycle_stats, // offset=49320
    pub prev_default_recycle_stats: ipa3_page_recycle_stats, // offset=49344
    pub prev_low_lat_data_recycle_stats: ipa3_page_recycle_stats, // offset=49368
    pub recycle_stats_collection_lock: mutex, // offset=49392
    pub ssr_lock: mutex, // offset=49416
    pub rmnet_napi_enable: bool, // offset=49440
    _pad_35: [u8; 3],
    pub is_suspend_mode_enabled: atomic_t, // offset=49444
}
unsafe impl Sync for ipa3_context {}
const _: [(); 49448] = [(); core::mem::size_of::<ipa3_context>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_context, coal_stopped)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_context, cdev)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_context, ep)];
const _: [(); 17416] = [(); core::mem::offset_of!(ipa3_context, skip_ep_cfg_shadow)];
const _: [(); 17456] = [(); core::mem::offset_of!(ipa3_context, ep_flt_bitmap)];
const _: [(); 17464] = [(); core::mem::offset_of!(ipa3_context, ep_flt_num)];
const _: [(); 17468] = [(); core::mem::offset_of!(ipa3_context, resume_on_connect)];
const _: [(); 17608] = [(); core::mem::offset_of!(ipa3_context, flt_tbl)];
const _: [(); 28552] = [(); core::mem::offset_of!(ipa3_context, flt_rule_ids)];
const _: [(); 28600] = [(); core::mem::offset_of!(ipa3_context, mmio)];
const _: [(); 28608] = [(); core::mem::offset_of!(ipa3_context, ipa_wrapper_base)];
const _: [(); 28612] = [(); core::mem::offset_of!(ipa3_context, ipa_wrapper_size)];
const _: [(); 28616] = [(); core::mem::offset_of!(ipa3_context, ipa_cfg_offset)];
const _: [(); 28620] = [(); core::mem::offset_of!(ipa3_context, set_evict_reg)];
const _: [(); 28624] = [(); core::mem::offset_of!(ipa3_context, hdr_tbl)];
const _: [(); 29056] = [(); core::mem::offset_of!(ipa3_context, hdr_proc_ctx_tbl)];
const _: [(); 29152] = [(); core::mem::offset_of!(ipa3_context, rt_tbl_set)];
const _: [(); 29248] = [(); core::mem::offset_of!(ipa3_context, reap_rt_tbl_set)];
const _: [(); 29344] = [(); core::mem::offset_of!(ipa3_context, flt_rule_cache)];
const _: [(); 29352] = [(); core::mem::offset_of!(ipa3_context, rt_rule_cache)];
const _: [(); 29360] = [(); core::mem::offset_of!(ipa3_context, hdr_cache)];
const _: [(); 29368] = [(); core::mem::offset_of!(ipa3_context, hdr_offset_cache)];
const _: [(); 29376] = [(); core::mem::offset_of!(ipa3_context, fnr_stats_cache)];
const _: [(); 29384] = [(); core::mem::offset_of!(ipa3_context, hdr_proc_ctx_cache)];
const _: [(); 29392] = [(); core::mem::offset_of!(ipa3_context, hdr_proc_ctx_offset_cache)];
const _: [(); 29400] = [(); core::mem::offset_of!(ipa3_context, rt_tbl_cache)];
const _: [(); 29408] = [(); core::mem::offset_of!(ipa3_context, tx_pkt_wrapper_cache)];
const _: [(); 29416] = [(); core::mem::offset_of!(ipa3_context, rx_pkt_wrapper_cache)];
const _: [(); 29424] = [(); core::mem::offset_of!(ipa3_context, rt_idx_bitmap)];
const _: [(); 29440] = [(); core::mem::offset_of!(ipa3_context, lock)];
const _: [(); 29464] = [(); core::mem::offset_of!(ipa3_context, smem_sz)];
const _: [(); 29466] = [(); core::mem::offset_of!(ipa3_context, smem_restricted_bytes)];
const _: [(); 29468] = [(); core::mem::offset_of!(ipa3_context, smem_reqd_sz)];
const _: [(); 29472] = [(); core::mem::offset_of!(ipa3_context, nat_mem)];
const _: [(); 29968] = [(); core::mem::offset_of!(ipa3_context, ipv6ct_mem)];
const _: [(); 30216] = [(); core::mem::offset_of!(ipa3_context, excp_hdr_hdl)];
const _: [(); 30220] = [(); core::mem::offset_of!(ipa3_context, dflt_v4_rt_rule_hdl)];
const _: [(); 30224] = [(); core::mem::offset_of!(ipa3_context, dflt_v6_rt_rule_hdl)];
const _: [(); 30228] = [(); core::mem::offset_of!(ipa3_context, aggregation_type)];
const _: [(); 30232] = [(); core::mem::offset_of!(ipa3_context, aggregation_byte_limit)];
const _: [(); 30236] = [(); core::mem::offset_of!(ipa3_context, aggregation_time_limit)];
const _: [(); 30240] = [(); core::mem::offset_of!(ipa3_context, hdr_proc_ctx_tbl_lcl)];
const _: [(); 30248] = [(); core::mem::offset_of!(ipa3_context, hdr_sys_mem)];
const _: [(); 30272] = [(); core::mem::offset_of!(ipa3_context, hdr_proc_ctx_mem)];
const _: [(); 30296] = [(); core::mem::offset_of!(ipa3_context, rt_tbl_hash_lcl)];
const _: [(); 30298] = [(); core::mem::offset_of!(ipa3_context, rt_tbl_nhash_lcl)];
const _: [(); 30300] = [(); core::mem::offset_of!(ipa3_context, flt_tbl_hash_lcl)];
const _: [(); 30302] = [(); core::mem::offset_of!(ipa3_context, flt_tbl_nhash_lcl)];
const _: [(); 30304] = [(); core::mem::offset_of!(ipa3_context, flt_tbl_nhash_lcl_list)];
const _: [(); 30336] = [(); core::mem::offset_of!(ipa3_context, ipa3_active_clients)];
const _: [(); 30368] = [(); core::mem::offset_of!(ipa3_context, ipa3_active_clients_logging)];
const _: [(); 31752] = [(); core::mem::offset_of!(ipa3_context, power_mgmt_wq)];
const _: [(); 31760] = [(); core::mem::offset_of!(ipa3_context, transport_power_mgmt_wq)];
const _: [(); 31768] = [(); core::mem::offset_of!(ipa3_context, tag_process_before_gating)];
const _: [(); 31776] = [(); core::mem::offset_of!(ipa3_context, transport_pm)];
const _: [(); 31808] = [(); core::mem::offset_of!(ipa3_context, gsi_evt_comm_hdl)];
const _: [(); 31816] = [(); core::mem::offset_of!(ipa3_context, gsi_evt_comm_ring_rem)];
const _: [(); 31820] = [(); core::mem::offset_of!(ipa3_context, clnt_hdl_cmd)];
const _: [(); 31824] = [(); core::mem::offset_of!(ipa3_context, clnt_hdl_data_in)];
const _: [(); 31828] = [(); core::mem::offset_of!(ipa3_context, clnt_hdl_data_out)];
const _: [(); 31832] = [(); core::mem::offset_of!(ipa3_context, disconnect_lock)];
const _: [(); 31836] = [(); core::mem::offset_of!(ipa3_context, a5_pipe_index)];
const _: [(); 31840] = [(); core::mem::offset_of!(ipa3_context, intf_list)];
const _: [(); 31856] = [(); core::mem::offset_of!(ipa3_context, msg_list)];
const _: [(); 31872] = [(); core::mem::offset_of!(ipa3_context, pull_msg_list)];
const _: [(); 31888] = [(); core::mem::offset_of!(ipa3_context, msg_lock)];
const _: [(); 31912] = [(); core::mem::offset_of!(ipa3_context, msg_wlan_client_list)];
const _: [(); 31928] = [(); core::mem::offset_of!(ipa3_context, msg_wlan_client_lock)];
const _: [(); 31952] = [(); core::mem::offset_of!(ipa3_context, msg_waitq)];
const _: [(); 31976] = [(); core::mem::offset_of!(ipa3_context, ipa_hw_type)];
const _: [(); 31980] = [(); core::mem::offset_of!(ipa3_context, hw_type_index)];
const _: [(); 31984] = [(); core::mem::offset_of!(ipa3_context, ipa3_hw_mode)];
const _: [(); 31988] = [(); core::mem::offset_of!(ipa3_context, gsi_ver)];
const _: [(); 31992] = [(); core::mem::offset_of!(ipa3_context, platform_type)];
const _: [(); 31996] = [(); core::mem::offset_of!(ipa3_context, ipa_config_is_mhi)];
const _: [(); 31997] = [(); core::mem::offset_of!(ipa3_context, use_ipa_teth_bridge)];
const _: [(); 31998] = [(); core::mem::offset_of!(ipa3_context, modem_cfg_emb_pipe_flt)];
const _: [(); 31999] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi2)];
const _: [(); 32000] = [(); core::mem::offset_of!(ipa3_context, ipa_config_is_auto)];
const _: [(); 32001] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi2_over_gsi)];
const _: [(); 32002] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi3_over_gsi)];
const _: [(); 32003] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi_opt_dpath)];
const _: [(); 32004] = [(); core::mem::offset_of!(ipa3_context, ipa_endp_delay_wa)];
const _: [(); 32005] = [(); core::mem::offset_of!(ipa3_context, lan_coal_enable)];
const _: [(); 32006] = [(); core::mem::offset_of!(ipa3_context, ipa_fltrt_not_hashable)];
const _: [(); 32007] = [(); core::mem::offset_of!(ipa3_context, use_xbl_boot)];
const _: [(); 32008] = [(); core::mem::offset_of!(ipa3_context, use_64_bit_dma_mask)];
const _: [(); 32016] = [(); core::mem::offset_of!(ipa3_context, stats)];
const _: [(); 33856] = [(); core::mem::offset_of!(ipa3_context, smem_pipe_mem)];
const _: [(); 33864] = [(); core::mem::offset_of!(ipa3_context, logbuf)];
const _: [(); 33872] = [(); core::mem::offset_of!(ipa3_context, logbuf_low)];
const _: [(); 33880] = [(); core::mem::offset_of!(ipa3_context, logbuf_clk)];
const _: [(); 33888] = [(); core::mem::offset_of!(ipa3_context, ctrl)];
const _: [(); 33896] = [(); core::mem::offset_of!(ipa3_context, ipa_idr)];
const _: [(); 33920] = [(); core::mem::offset_of!(ipa3_context, master_pdev)];
const _: [(); 33928] = [(); core::mem::offset_of!(ipa3_context, pdev)];
const _: [(); 33936] = [(); core::mem::offset_of!(ipa3_context, uc_pdev)];
const _: [(); 33944] = [(); core::mem::offset_of!(ipa3_context, idr_lock)];
const _: [(); 33948] = [(); core::mem::offset_of!(ipa3_context, enable_clock_scaling)];
const _: [(); 33952] = [(); core::mem::offset_of!(ipa3_context, enable_napi_chain)];
const _: [(); 33956] = [(); core::mem::offset_of!(ipa3_context, curr_ipa_clk_rate)];
const _: [(); 33960] = [(); core::mem::offset_of!(ipa3_context, q6_proxy_clk_vote_valid)];
const _: [(); 33968] = [(); core::mem::offset_of!(ipa3_context, q6_proxy_clk_vote_mutex)];
const _: [(); 33992] = [(); core::mem::offset_of!(ipa3_context, q6_proxy_clk_vote_cnt)];
const _: [(); 33996] = [(); core::mem::offset_of!(ipa3_context, ipa_num_pipes)];
const _: [(); 34000] = [(); core::mem::offset_of!(ipa3_context, pkt_init_imm)];
const _: [(); 34288] = [(); core::mem::offset_of!(ipa3_context, pkt_init_imm_opcode)];
const _: [(); 34296] = [(); core::mem::offset_of!(ipa3_context, wc_memb)];
const _: [(); 34344] = [(); core::mem::offset_of!(ipa3_context, uc_ctx)];
const _: [(); 42784] = [(); core::mem::offset_of!(ipa3_context, uc_wdi_ctx)];
const _: [(); 42824] = [(); core::mem::offset_of!(ipa3_context, uc_ntn_ctx)];
const _: [(); 42872] = [(); core::mem::offset_of!(ipa3_context, uc_wigig_ctx)];
const _: [(); 42896] = [(); core::mem::offset_of!(ipa3_context, wan_rx_ring_size)];
const _: [(); 42900] = [(); core::mem::offset_of!(ipa3_context, lan_rx_ring_size)];
const _: [(); 42904] = [(); core::mem::offset_of!(ipa3_context, skip_uc_pipe_reset)];
const _: [(); 42908] = [(); core::mem::offset_of!(ipa3_context, mpm_ring_size_dl)];
const _: [(); 42912] = [(); core::mem::offset_of!(ipa3_context, mpm_ring_size_dl_cache)];
const _: [(); 42916] = [(); core::mem::offset_of!(ipa3_context, mpm_ring_size_ul_cache)];
const _: [(); 42920] = [(); core::mem::offset_of!(ipa3_context, mpm_ring_size_ul)];
const _: [(); 42924] = [(); core::mem::offset_of!(ipa3_context, mpm_teth_aggr_size)];
const _: [(); 42928] = [(); core::mem::offset_of!(ipa3_context, mpm_uc_thresh)];
const _: [(); 42936] = [(); core::mem::offset_of!(ipa3_context, gsi_dev_hdl)];
const _: [(); 42944] = [(); core::mem::offset_of!(ipa3_context, ee)];
const _: [(); 42948] = [(); core::mem::offset_of!(ipa3_context, apply_rg10_wa)];
const _: [(); 42949] = [(); core::mem::offset_of!(ipa3_context, gsi_ch20_wa)];
const _: [(); 42950] = [(); core::mem::offset_of!(ipa3_context, s1_bypass_arr)];
const _: [(); 42960] = [(); core::mem::offset_of!(ipa3_context, wdi_map_cnt)];
const _: [(); 42968] = [(); core::mem::offset_of!(ipa3_context, w_lock)];
const _: [(); 42976] = [(); core::mem::offset_of!(ipa3_context, wakelock_ref_cnt)];
const _: [(); 42984] = [(); core::mem::offset_of!(ipa3_context, ipa_client_apps_wan_cons_agg_gro)];
const _: [(); 42988] = [(); core::mem::offset_of!(ipa3_context, ipacm_client)];
const _: [(); 43276] = [(); core::mem::offset_of!(ipa3_context, tethered_flow_control)];
const _: [(); 43277] = [(); core::mem::offset_of!(ipa3_context, ipa_initialization_complete)];
const _: [(); 43280] = [(); core::mem::offset_of!(ipa3_context, ipa_ready_cb_list)];
const _: [(); 43296] = [(); core::mem::offset_of!(ipa3_context, init_completion_obj)];
const _: [(); 43328] = [(); core::mem::offset_of!(ipa3_context, uc_loaded_completion_obj)];
const _: [(); 43360] = [(); core::mem::offset_of!(ipa3_context, smp2p_info)];
const _: [(); 43384] = [(); core::mem::offset_of!(ipa3_context, mhi_evid_limits)];
const _: [(); 43392] = [(); core::mem::offset_of!(ipa3_context, ipa_tz_unlock_reg_num)];
const _: [(); 43400] = [(); core::mem::offset_of!(ipa3_context, ipa_tz_unlock_reg)];
const _: [(); 43408] = [(); core::mem::offset_of!(ipa3_context, dma_task_info)];
const _: [(); 43440] = [(); core::mem::offset_of!(ipa3_context, hw_stats)];
const _: [(); 43448] = [(); core::mem::offset_of!(ipa3_context, flt_rt_counters)];
const _: [(); 43608] = [(); core::mem::offset_of!(ipa3_context, ipa_cne_evt_req_cache)];
const _: [(); 44528] = [(); core::mem::offset_of!(ipa3_context, num_ipa_cne_evt_req)];
const _: [(); 44536] = [(); core::mem::offset_of!(ipa3_context, ipa_cne_evt_lock)];
const _: [(); 44560] = [(); core::mem::offset_of!(ipa3_context, vlan_mode_iface)];
const _: [(); 44565] = [(); core::mem::offset_of!(ipa3_context, wdi_over_pcie)];
const _: [(); 44568] = [(); core::mem::offset_of!(ipa3_context, entire_ipa_block_size)];
const _: [(); 44572] = [(); core::mem::offset_of!(ipa3_context, do_register_collection_on_crash)];
const _: [(); 44573] = [(); core::mem::offset_of!(ipa3_context, do_testbus_collection_on_crash)];
const _: [(); 44574] = [(); core::mem::offset_of!(ipa3_context, do_non_tn_collection_on_crash)];
const _: [(); 44575] = [(); core::mem::offset_of!(ipa3_context, do_ram_collection_on_crash)];
const _: [(); 44576] = [(); core::mem::offset_of!(ipa3_context, secure_debug_check_action)];
const _: [(); 44580] = [(); core::mem::offset_of!(ipa3_context, sd_state)];
const _: [(); 44584] = [(); core::mem::offset_of!(ipa3_context, reg_collection_base)];
const _: [(); 44592] = [(); core::mem::offset_of!(ipa3_context, wdi2_ctx)];
const _: [(); 44672] = [(); core::mem::offset_of!(ipa3_context, pc_mbox)];
const _: [(); 44736] = [(); core::mem::offset_of!(ipa3_context, wdi3_ctx)];
const _: [(); 44752] = [(); core::mem::offset_of!(ipa3_context, usb_ctx)];
const _: [(); 44768] = [(); core::mem::offset_of!(ipa3_context, mhip_ctx)];
const _: [(); 44784] = [(); core::mem::offset_of!(ipa3_context, aqc_ctx)];
const _: [(); 44800] = [(); core::mem::offset_of!(ipa3_context, rtk_ctx)];
const _: [(); 44816] = [(); core::mem::offset_of!(ipa3_context, ntn_ctx)];
const _: [(); 44832] = [(); core::mem::offset_of!(ipa3_context, ipa_clk_vote)];
const _: [(); 44836] = [(); core::mem::offset_of!(ipa3_context, gsi_status)];
const _: [(); 44840] = [(); core::mem::offset_of!(ipa3_context, client_lock_unlock)];
const _: [(); 44856] = [(); core::mem::offset_of!(ipa3_context, fw_load_data)];
const _: [(); 44888] = [(); core::mem::offset_of!(ipa3_context, get_teth_port_state)];
const _: [(); 44904] = [(); core::mem::offset_of!(ipa3_context, is_ssr)];
const _: [(); 44908] = [(); core::mem::offset_of!(ipa3_context, deepsleep)];
const _: [(); 44912] = [(); core::mem::offset_of!(ipa3_context, subsystem_get_retval)];
const _: [(); 44920] = [(); core::mem::offset_of!(ipa3_context, gsi_info)];
const _: [(); 45074] = [(); core::mem::offset_of!(ipa3_context, ipa_wan_skb_page)];
const _: [(); 45075] = [(); core::mem::offset_of!(ipa3_context, fnr_info)];
const _: [(); 45078] = [(); core::mem::offset_of!(ipa3_context, lan_rx_napi_enable)];
const _: [(); 45079] = [(); core::mem::offset_of!(ipa3_context, tx_napi_enable)];
const _: [(); 45080] = [(); core::mem::offset_of!(ipa3_context, tx_poll)];
const _: [(); 45088] = [(); core::mem::offset_of!(ipa3_context, generic_ndev)];
const _: [(); 45096] = [(); core::mem::offset_of!(ipa3_context, napi_lan_rx)];
const _: [(); 45608] = [(); core::mem::offset_of!(ipa3_context, icc_num_cases)];
const _: [(); 45612] = [(); core::mem::offset_of!(ipa3_context, icc_num_paths)];
const _: [(); 45616] = [(); core::mem::offset_of!(ipa3_context, icc_clk)];
const _: [(); 45776] = [(); core::mem::offset_of!(ipa3_context, coal_cmd_pyld)];
const _: [(); 45800] = [(); core::mem::offset_of!(ipa3_context, ulso_wa_cmd)];
const _: [(); 45824] = [(); core::mem::offset_of!(ipa3_context, tx_wrapper_cache_max_size)];
const _: [(); 45828] = [(); core::mem::offset_of!(ipa3_context, ipa_gen_rx_cmn_page_pool_sz_factor)];
const _: [(); 45832] = [(); core::mem::offset_of!(ipa3_context, ipa_gen_rx_cmn_temp_pool_sz_factor)];
const _: [(); 45836] = [(); core::mem::offset_of!(ipa3_context, ipa_gen_rx_ll_pool_sz_factor)];
const _: [(); 45840] = [(); core::mem::offset_of!(ipa3_context, ipa_temp_pool_capacity)];
const _: [(); 45848] = [(); core::mem::offset_of!(ipa3_context, app_clock_vote)];
const _: [(); 45880] = [(); core::mem::offset_of!(ipa3_context, clients_registered)];
const _: [(); 45881] = [(); core::mem::offset_of!(ipa3_context, ipa_gpi_event_rp_ddr)];
const _: [(); 45882] = [(); core::mem::offset_of!(ipa3_context, rmnet_ctl_enable)];
const _: [(); 45883] = [(); core::mem::offset_of!(ipa3_context, rmnet_ll_enable)];
const _: [(); 45888] = [(); core::mem::offset_of!(ipa3_context, gsi_fw_file_name)];
const _: [(); 45896] = [(); core::mem::offset_of!(ipa3_context, uc_fw_file_name)];
const _: [(); 45904] = [(); core::mem::offset_of!(ipa3_context, eth_info)];
const _: [(); 47152] = [(); core::mem::offset_of!(ipa3_context, ipa_wan_aggr_pkt_cnt)];
const _: [(); 47156] = [(); core::mem::offset_of!(ipa3_context, ipa_mhi_proxy)];
const _: [(); 47160] = [(); core::mem::offset_of!(ipa3_context, num_smmu_cb_probed)];
const _: [(); 47164] = [(); core::mem::offset_of!(ipa3_context, max_num_smmu_cb)];
const _: [(); 47168] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi3_2g_holb_timeout)];
const _: [(); 47172] = [(); core::mem::offset_of!(ipa3_context, ipa_wdi3_5g_holb_timeout)];
const _: [(); 47176] = [(); core::mem::offset_of!(ipa3_context, is_wdi3_tx1_needed)];
const _: [(); 47177] = [(); core::mem::offset_of!(ipa3_context, ipa_endp_delay_wa_v2)];
const _: [(); 47180] = [(); core::mem::offset_of!(ipa3_context, pkt_init_ex_imm_opcode)];
const _: [(); 47184] = [(); core::mem::offset_of!(ipa3_context, pkt_init_mem)];
const _: [(); 47208] = [(); core::mem::offset_of!(ipa3_context, pkt_init_ex_mem)];
const _: [(); 47232] = [(); core::mem::offset_of!(ipa3_context, pkt_init_ex_imm)];
const _: [(); 48120] = [(); core::mem::offset_of!(ipa3_context, is_modem_up)];
const _: [(); 48121] = [(); core::mem::offset_of!(ipa3_context, ulso_supported)];
const _: [(); 48122] = [(); core::mem::offset_of!(ipa3_context, ulso_ip_id_min)];
const _: [(); 48124] = [(); core::mem::offset_of!(ipa3_context, ulso_ip_id_max)];
const _: [(); 48126] = [(); core::mem::offset_of!(ipa3_context, use_pm_wrapper)];
const _: [(); 48127] = [(); core::mem::offset_of!(ipa3_context, page_poll_threshold)];
const _: [(); 48128] = [(); core::mem::offset_of!(ipa3_context, wan_common_page_pool)];
const _: [(); 48129] = [(); core::mem::offset_of!(ipa3_context, use_tput_est_ep)];
const _: [(); 48132] = [(); core::mem::offset_of!(ipa3_context, eogre_cache)];
const _: [(); 48264] = [(); core::mem::offset_of!(ipa3_context, eogre_enabled)];
const _: [(); 48265] = [(); core::mem::offset_of!(ipa3_context, is_device_crashed)];
const _: [(); 48266] = [(); core::mem::offset_of!(ipa3_context, ulso_wa)];
const _: [(); 48272] = [(); core::mem::offset_of!(ipa3_context, gsi_msi_addr)];
const _: [(); 48280] = [(); core::mem::offset_of!(ipa3_context, notifier_lock)];
const _: [(); 48288] = [(); core::mem::offset_of!(ipa3_context, ipa_rmnet_notifier_list_internal)];
const _: [(); 48296] = [(); core::mem::offset_of!(ipa3_context, notifier_block_list_head)];
const _: [(); 48312] = [(); core::mem::offset_of!(ipa3_context, ipa_rmnet_notifier_enabled)];
const _: [(); 48313] = [(); core::mem::offset_of!(ipa3_context, buff_above_thresh_for_def_pipe_notified)];
const _: [(); 48314] = [(); core::mem::offset_of!(ipa3_context, buff_above_thresh_for_coal_pipe_notified)];
const _: [(); 48315] = [(); core::mem::offset_of!(ipa3_context, buff_above_thresh_for_ll_pipe_notified)];
const _: [(); 48316] = [(); core::mem::offset_of!(ipa3_context, buff_below_thresh_for_def_pipe_notified)];
const _: [(); 48317] = [(); core::mem::offset_of!(ipa3_context, buff_below_thresh_for_coal_pipe_notified)];
const _: [(); 48318] = [(); core::mem::offset_of!(ipa3_context, buff_below_thresh_for_ll_pipe_notified)];
const _: [(); 48319] = [(); core::mem::offset_of!(ipa3_context, free_page_task_scheduled)];
const _: [(); 48320] = [(); core::mem::offset_of!(ipa3_context, mhi_ctrl_state)];
const _: [(); 48328] = [(); core::mem::offset_of!(ipa3_context, uc_act_tbl)];
const _: [(); 48352] = [(); core::mem::offset_of!(ipa3_context, uc_act_tbl_valid)];
const _: [(); 48360] = [(); core::mem::offset_of!(ipa3_context, act_tbl_lock)];
const _: [(); 48384] = [(); core::mem::offset_of!(ipa3_context, uc_act_tbl_total)];
const _: [(); 48388] = [(); core::mem::offset_of!(ipa3_context, uc_act_tbl_next_index)];
const _: [(); 48392] = [(); core::mem::offset_of!(ipa3_context, ipa_pil_load)];
const _: [(); 48396] = [(); core::mem::offset_of!(ipa3_context, ipa_max_napi_sort_page_thrshld)];
const _: [(); 48400] = [(); core::mem::offset_of!(ipa3_context, page_wq_reschd_time)];
const _: [(); 48404] = [(); core::mem::offset_of!(ipa3_context, coal_ipv4_id_ignore)];
const _: [(); 48408] = [(); core::mem::offset_of!(ipa3_context, minidump_list_head)];
const _: [(); 48424] = [(); core::mem::offset_of!(ipa3_context, per_stats_smem_pa)];
const _: [(); 48432] = [(); core::mem::offset_of!(ipa3_context, per_stats_smem_va)];
const _: [(); 48440] = [(); core::mem::offset_of!(ipa3_context, ipa_smem_size)];
const _: [(); 48444] = [(); core::mem::offset_of!(ipa3_context, is_dual_pine_config)];
const _: [(); 48448] = [(); core::mem::offset_of!(ipa3_context, collect_recycle_stats_wq)];
const _: [(); 48456] = [(); core::mem::offset_of!(ipa3_context, recycle_stats)];
const _: [(); 49320] = [(); core::mem::offset_of!(ipa3_context, prev_coal_recycle_stats)];
const _: [(); 49344] = [(); core::mem::offset_of!(ipa3_context, prev_default_recycle_stats)];
const _: [(); 49368] = [(); core::mem::offset_of!(ipa3_context, prev_low_lat_data_recycle_stats)];
const _: [(); 49392] = [(); core::mem::offset_of!(ipa3_context, recycle_stats_collection_lock)];
const _: [(); 49416] = [(); core::mem::offset_of!(ipa3_context, ssr_lock)];
const _: [(); 49440] = [(); core::mem::offset_of!(ipa3_context, rmnet_napi_enable)];
const _: [(); 49444] = [(); core::mem::offset_of!(ipa3_context, is_suspend_mode_enabled)];

// module-local | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_controller {
    pub mem_partition: *mut ipa3_mem_partition, // offset=0
    pub ipa_clk_rate_turbo: u32, // offset=8
    pub ipa_clk_rate_nominal: u32, // offset=12
    pub ipa_clk_rate_svs: u32, // offset=16
    pub ipa_clk_rate_svs2: u32, // offset=20
    pub clock_scaling_bw_threshold_turbo: u32, // offset=24
    pub clock_scaling_bw_threshold_nominal: u32, // offset=28
    pub clock_scaling_bw_threshold_svs: u32, // offset=32
    pub ipa_reg_base_ofst: u32, // offset=36
    pub max_holb_tmr_val: u32, // offset=40
    _pad_0: [u8; 4],
    pub ipa_sram_read_settings: Option<unsafe extern "C" fn()>, // offset=48
    pub ipa_init_sram: Option<unsafe extern "C" fn() -> i32>, // offset=56
    pub ipa_init_hdr: Option<unsafe extern "C" fn() -> i32>, // offset=64
    pub ipa_init_rt4: Option<unsafe extern "C" fn() -> i32>, // offset=72
    pub ipa_init_rt6: Option<unsafe extern "C" fn() -> i32>, // offset=80
    pub ipa_init_flt4: Option<unsafe extern "C" fn() -> i32>, // offset=88
    pub ipa_init_flt6: Option<unsafe extern "C" fn() -> i32>, // offset=96
    pub ipa3_read_ep_reg: Option<unsafe extern "C" fn(*mut u8, i32, i32) -> i32>, // offset=104
    pub ipa3_commit_flt: Option<unsafe extern "C" fn(u32) -> i32>, // offset=112
    pub ipa3_commit_rt: Option<unsafe extern "C" fn(u32) -> i32>, // offset=120
    pub ipa3_commit_hdr: Option<unsafe extern "C" fn() -> i32>, // offset=128
    pub ipa3_enable_clks: Option<unsafe extern "C" fn()>, // offset=136
    pub ipa3_disable_clks: Option<unsafe extern "C" fn()>, // offset=144
    pub icc_path: [*mut icc_path; 4], // offset=152
}
unsafe impl Sync for ipa3_controller {}
const _: [(); 184] = [(); core::mem::size_of::<ipa3_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_controller>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_controller, mem_partition)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_controller, ipa_clk_rate_turbo)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_controller, ipa_clk_rate_nominal)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_controller, ipa_clk_rate_svs)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_controller, ipa_clk_rate_svs2)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_controller, clock_scaling_bw_threshold_turbo)];
const _: [(); 28] = [(); core::mem::offset_of!(ipa3_controller, clock_scaling_bw_threshold_nominal)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_controller, clock_scaling_bw_threshold_svs)];
const _: [(); 36] = [(); core::mem::offset_of!(ipa3_controller, ipa_reg_base_ofst)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_controller, max_holb_tmr_val)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_controller, ipa_sram_read_settings)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_sram)];
const _: [(); 64] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_hdr)];
const _: [(); 72] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_rt4)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_rt6)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_flt4)];
const _: [(); 96] = [(); core::mem::offset_of!(ipa3_controller, ipa_init_flt6)];
const _: [(); 104] = [(); core::mem::offset_of!(ipa3_controller, ipa3_read_ep_reg)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_controller, ipa3_commit_flt)];
const _: [(); 120] = [(); core::mem::offset_of!(ipa3_controller, ipa3_commit_rt)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa3_controller, ipa3_commit_hdr)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_controller, ipa3_enable_clks)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_controller, ipa3_disable_clks)];
const _: [(); 152] = [(); core::mem::offset_of!(ipa3_controller, icc_path)];

// module-local | clang sizeof=480 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_ep_context {
    pub valid: i32, // offset=0
    pub client: u32, // offset=4
    pub gsi_chan_hdl: u64, // offset=8
    pub gsi_evt_ring_hdl: u64, // offset=16
    pub gsi_mem_info: ipa_gsi_ep_mem_info, // offset=24
    pub chan_scratch: gsi_channel_scratch, // offset=88
    pub xfer_notify: gsi_chan_xfer_notify, // offset=112
    pub xfer_notify_valid: bool, // offset=136
    _pad_0: [u8; 7],
    pub cfg: ipa_ep_cfg, // offset=144
    pub holb: ipa_ep_cfg_holb, // offset=336
    pub status: ipahal_reg_ep_cfg_status, // offset=352
    pub dst_pipe_index: u32, // offset=356
    pub rt_tbl_idx: u32, // offset=360
    _pad_1: [u8; 4],
    pub r#priv: *mut core::ffi::c_void, // offset=368
    pub client_notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, // offset=376
    pub avail_fifo_desc: atomic_t, // offset=384
    pub dflt_flt4_rule_hdl: u32, // offset=388
    pub dflt_flt6_rule_hdl: u32, // offset=392
    pub dl_flt4_rule_hdl: u32, // offset=396
    pub dl_flt6_rule_hdl: u32, // offset=400
    pub skip_ep_cfg: bool, // offset=404
    pub keep_ipa_awake: bool, // offset=405
    _pad_2: [u8; 2],
    pub wstats: ipa3_wlan_stats, // offset=408
    pub uc_offload_state: u32, // offset=448
    pub gsi_offload_state: u32, // offset=452
    pub disconnect_in_progress: atomic_t, // offset=456
    pub qmi_request_sent: u32, // offset=460
    pub eot_in_poll_err: u32, // offset=464
    pub ep_delay_set: bool, // offset=468
    _pad_3: [u8; 3],
    pub sys: *mut ipa3_sys_context, // offset=472
}
unsafe impl Sync for ipa3_ep_context {}
const _: [(); 480] = [(); core::mem::size_of::<ipa3_ep_context>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_ep_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_ep_context, valid)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_ep_context, client)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_ep_context, gsi_chan_hdl)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_ep_context, gsi_evt_ring_hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_ep_context, gsi_mem_info)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_ep_context, chan_scratch)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_ep_context, xfer_notify)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_ep_context, xfer_notify_valid)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_ep_context, cfg)];
const _: [(); 336] = [(); core::mem::offset_of!(ipa3_ep_context, holb)];
const _: [(); 352] = [(); core::mem::offset_of!(ipa3_ep_context, status)];
const _: [(); 356] = [(); core::mem::offset_of!(ipa3_ep_context, dst_pipe_index)];
const _: [(); 360] = [(); core::mem::offset_of!(ipa3_ep_context, rt_tbl_idx)];
const _: [(); 368] = [(); core::mem::offset_of!(ipa3_ep_context, r#priv)];
const _: [(); 376] = [(); core::mem::offset_of!(ipa3_ep_context, client_notify)];
const _: [(); 384] = [(); core::mem::offset_of!(ipa3_ep_context, avail_fifo_desc)];
const _: [(); 388] = [(); core::mem::offset_of!(ipa3_ep_context, dflt_flt4_rule_hdl)];
const _: [(); 392] = [(); core::mem::offset_of!(ipa3_ep_context, dflt_flt6_rule_hdl)];
const _: [(); 396] = [(); core::mem::offset_of!(ipa3_ep_context, dl_flt4_rule_hdl)];
const _: [(); 400] = [(); core::mem::offset_of!(ipa3_ep_context, dl_flt6_rule_hdl)];
const _: [(); 404] = [(); core::mem::offset_of!(ipa3_ep_context, skip_ep_cfg)];
const _: [(); 405] = [(); core::mem::offset_of!(ipa3_ep_context, keep_ipa_awake)];
const _: [(); 408] = [(); core::mem::offset_of!(ipa3_ep_context, wstats)];
const _: [(); 448] = [(); core::mem::offset_of!(ipa3_ep_context, uc_offload_state)];
const _: [(); 452] = [(); core::mem::offset_of!(ipa3_ep_context, gsi_offload_state)];
const _: [(); 456] = [(); core::mem::offset_of!(ipa3_ep_context, disconnect_in_progress)];
const _: [(); 460] = [(); core::mem::offset_of!(ipa3_ep_context, qmi_request_sent)];
const _: [(); 464] = [(); core::mem::offset_of!(ipa3_ep_context, eot_in_poll_err)];
const _: [(); 468] = [(); core::mem::offset_of!(ipa3_ep_context, ep_delay_set)];
const _: [(); 472] = [(); core::mem::offset_of!(ipa3_ep_context, sys)];

// module-local | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_eth_info {
    pub num_ch: u8, // offset=0
    _pad_0: [u8; 3],
    pub map: [ipa_eth_client_mapping; 5], // offset=4
}
unsafe impl Sync for ipa3_eth_info {}
const _: [(); 104] = [(); core::mem::size_of::<ipa3_eth_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3_eth_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_eth_info, num_ch)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_eth_info, map)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_flt_tbl {
    pub head_flt_rule_list: list_head, // offset=0
    pub rule_cnt: u32, // offset=16
    pub in_sys: [bool; 2], // offset=20
    _pad_0: [u8; 2],
    pub sz: [u32; 2], // offset=24
    pub curr_mem: [ipa_mem_buffer; 2], // offset=32
    pub prev_mem: [ipa_mem_buffer; 2], // offset=80
    pub sticky_rear: bool, // offset=128
    _pad_1: [u8; 7],
    pub rule_ids: *mut idr, // offset=136
    pub force_sys: [bool; 2], // offset=144
    _pad_2: [u8; 6],
}
unsafe impl Sync for ipa3_flt_tbl {}
const _: [(); 152] = [(); core::mem::size_of::<ipa3_flt_tbl>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_flt_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_flt_tbl, head_flt_rule_list)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_flt_tbl, rule_cnt)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_flt_tbl, in_sys)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_flt_tbl, sz)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_flt_tbl, curr_mem)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_flt_tbl, prev_mem)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa3_flt_tbl, sticky_rear)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_flt_tbl, rule_ids)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_flt_tbl, force_sys)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_hdr_proc_ctx_tbl {
    pub head_proc_ctx_entry_list: list_head, // offset=0
    pub head_offset_list: [list_head; 2], // offset=16
    pub head_free_offset_list: [list_head; 2], // offset=48
    pub proc_ctx_cnt: u32, // offset=80
    pub end: u32, // offset=84
    pub start_offset: u32, // offset=88
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa3_hdr_proc_ctx_tbl {}
const _: [(); 96] = [(); core::mem::size_of::<ipa3_hdr_proc_ctx_tbl>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_hdr_proc_ctx_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, head_proc_ctx_entry_list)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, head_offset_list)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, head_free_offset_list)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, proc_ctx_cnt)];
const _: [(); 84] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, end)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_hdr_proc_ctx_tbl, start_offset)];

// module-local | clang sizeof=216 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_hdr_tbl {
    pub head_hdr_entry_list: list_head, // offset=0
    pub head_offset_list: [list_head; 6], // offset=16
    pub head_free_offset_list: [list_head; 6], // offset=112
    pub hdr_cnt: u32, // offset=208
    pub end: u32, // offset=212
}
unsafe impl Sync for ipa3_hdr_tbl {}
const _: [(); 216] = [(); core::mem::size_of::<ipa3_hdr_tbl>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_hdr_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_hdr_tbl, head_hdr_entry_list)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_hdr_tbl, head_offset_list)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_hdr_tbl, head_free_offset_list)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa3_hdr_tbl, hdr_cnt)];
const _: [(); 212] = [(); core::mem::offset_of!(ipa3_hdr_tbl, end)];

// module-local | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_ipv6ct_mem {
    pub dev: ipa3_nat_ipv6ct_common_mem, // offset=0
}
unsafe impl Sync for ipa3_ipv6ct_mem {}
const _: [(); 248] = [(); core::mem::size_of::<ipa3_ipv6ct_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_ipv6ct_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_ipv6ct_mem, dev)];

// module-local | clang sizeof=376 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_mem_partition {
    pub ofst_start: u32, // offset=0
    pub v4_flt_hash_ofst: u32, // offset=4
    pub v4_flt_hash_size: u32, // offset=8
    pub v4_flt_hash_size_ddr: u32, // offset=12
    pub v4_flt_nhash_ofst: u32, // offset=16
    pub v4_flt_nhash_size: u32, // offset=20
    pub v4_flt_nhash_size_ddr: u32, // offset=24
    pub v6_flt_hash_ofst: u32, // offset=28
    pub v6_flt_hash_size: u32, // offset=32
    pub v6_flt_hash_size_ddr: u32, // offset=36
    pub v6_flt_nhash_ofst: u32, // offset=40
    pub v6_flt_nhash_size: u32, // offset=44
    pub v6_flt_nhash_size_ddr: u32, // offset=48
    pub v4_rt_num_index: u32, // offset=52
    pub v4_modem_rt_index_lo: u32, // offset=56
    pub v4_modem_rt_index_hi: u32, // offset=60
    pub v4_apps_rt_index_lo: u32, // offset=64
    pub v4_apps_rt_index_hi: u32, // offset=68
    pub v4_rt_hash_ofst: u32, // offset=72
    pub v4_rt_hash_size: u32, // offset=76
    pub v4_rt_hash_size_ddr: u32, // offset=80
    pub v4_rt_nhash_ofst: u32, // offset=84
    pub v4_rt_nhash_size: u32, // offset=88
    pub v4_rt_nhash_size_ddr: u32, // offset=92
    pub v6_rt_num_index: u32, // offset=96
    pub v6_modem_rt_index_lo: u32, // offset=100
    pub v6_modem_rt_index_hi: u32, // offset=104
    pub v6_apps_rt_index_lo: u32, // offset=108
    pub v6_apps_rt_index_hi: u32, // offset=112
    pub v6_rt_hash_ofst: u32, // offset=116
    pub v6_rt_hash_size: u32, // offset=120
    pub v6_rt_hash_size_ddr: u32, // offset=124
    pub v6_rt_nhash_ofst: u32, // offset=128
    pub v6_rt_nhash_size: u32, // offset=132
    pub v6_rt_nhash_size_ddr: u32, // offset=136
    pub modem_hdr_ofst: u32, // offset=140
    pub modem_hdr_size: u32, // offset=144
    pub apps_hdr_ofst: u32, // offset=148
    pub apps_hdr_size: u32, // offset=152
    pub apps_hdr_size_ddr: u32, // offset=156
    pub modem_hdr_proc_ctx_ofst: u32, // offset=160
    pub modem_hdr_proc_ctx_size: u32, // offset=164
    pub apps_hdr_proc_ctx_ofst: u32, // offset=168
    pub apps_hdr_proc_ctx_size: u32, // offset=172
    pub apps_hdr_proc_ctx_size_ddr: u32, // offset=176
    pub nat_tbl_ofst: u32, // offset=180
    pub nat_tbl_size: u32, // offset=184
    pub modem_comp_decomp_ofst: u32, // offset=188
    pub modem_comp_decomp_size: u32, // offset=192
    pub modem_ofst: u32, // offset=196
    pub modem_size: u32, // offset=200
    pub apps_v4_flt_hash_ofst: u32, // offset=204
    pub apps_v4_flt_hash_size: u32, // offset=208
    pub apps_v4_flt_nhash_ofst: u32, // offset=212
    pub apps_v4_flt_nhash_size: u32, // offset=216
    pub apps_v6_flt_hash_ofst: u32, // offset=220
    pub apps_v6_flt_hash_size: u32, // offset=224
    pub apps_v6_flt_nhash_ofst: u32, // offset=228
    pub apps_v6_flt_nhash_size: u32, // offset=232
    pub uc_info_ofst: u32, // offset=236
    pub uc_info_size: u32, // offset=240
    pub end_ofst: u32, // offset=244
    pub apps_v4_rt_hash_ofst: u32, // offset=248
    pub apps_v4_rt_hash_size: u32, // offset=252
    pub apps_v4_rt_nhash_ofst: u32, // offset=256
    pub apps_v4_rt_nhash_size: u32, // offset=260
    pub apps_v6_rt_hash_ofst: u32, // offset=264
    pub apps_v6_rt_hash_size: u32, // offset=268
    pub apps_v6_rt_nhash_ofst: u32, // offset=272
    pub apps_v6_rt_nhash_size: u32, // offset=276
    pub uc_descriptor_ram_ofst: u32, // offset=280
    pub uc_descriptor_ram_size: u32, // offset=284
    pub pdn_config_ofst: u32, // offset=288
    pub pdn_config_size: u32, // offset=292
    pub stats_quota_q6_ofst: u32, // offset=296
    pub stats_quota_q6_size: u32, // offset=300
    pub stats_quota_ap_ofst: u32, // offset=304
    pub stats_quota_ap_size: u32, // offset=308
    pub stats_tethering_ofst: u32, // offset=312
    pub stats_tethering_size: u32, // offset=316
    pub stats_fnr_ofst: u32, // offset=320
    pub stats_fnr_size: u32, // offset=324
    pub uc_ofst: u32, // offset=328
    pub uc_size: u32, // offset=332
    pub stats_flt_v4_ofst: u32, // offset=336
    pub stats_flt_v4_size: u32, // offset=340
    pub stats_flt_v6_ofst: u32, // offset=344
    pub stats_flt_v6_size: u32, // offset=348
    pub stats_rt_v4_ofst: u32, // offset=352
    pub stats_rt_v4_size: u32, // offset=356
    pub stats_rt_v6_ofst: u32, // offset=360
    pub stats_rt_v6_size: u32, // offset=364
    pub stats_drop_ofst: u32, // offset=368
    pub stats_drop_size: u32, // offset=372
}
unsafe impl Sync for ipa3_mem_partition {}
const _: [(); 376] = [(); core::mem::size_of::<ipa3_mem_partition>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3_mem_partition>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_mem_partition, ofst_start)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_hash_ofst)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_hash_size)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_hash_size_ddr)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_nhash_ofst)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_nhash_size)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_flt_nhash_size_ddr)];
const _: [(); 28] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_hash_ofst)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_hash_size)];
const _: [(); 36] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_hash_size_ddr)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_nhash_ofst)];
const _: [(); 44] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_nhash_size)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_flt_nhash_size_ddr)];
const _: [(); 52] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_num_index)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_modem_rt_index_lo)];
const _: [(); 60] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_modem_rt_index_hi)];
const _: [(); 64] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_apps_rt_index_lo)];
const _: [(); 68] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_apps_rt_index_hi)];
const _: [(); 72] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_hash_ofst)];
const _: [(); 76] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_hash_size)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_hash_size_ddr)];
const _: [(); 84] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_nhash_ofst)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_nhash_size)];
const _: [(); 92] = [(); core::mem::offset_of!(ipa3_mem_partition, v4_rt_nhash_size_ddr)];
const _: [(); 96] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_num_index)];
const _: [(); 100] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_modem_rt_index_lo)];
const _: [(); 104] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_modem_rt_index_hi)];
const _: [(); 108] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_apps_rt_index_lo)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_apps_rt_index_hi)];
const _: [(); 116] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_hash_ofst)];
const _: [(); 120] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_hash_size)];
const _: [(); 124] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_hash_size_ddr)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_nhash_ofst)];
const _: [(); 132] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_nhash_size)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_mem_partition, v6_rt_nhash_size_ddr)];
const _: [(); 140] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_hdr_ofst)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_hdr_size)];
const _: [(); 148] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_ofst)];
const _: [(); 152] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_size)];
const _: [(); 156] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_size_ddr)];
const _: [(); 160] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_hdr_proc_ctx_ofst)];
const _: [(); 164] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_hdr_proc_ctx_size)];
const _: [(); 168] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_proc_ctx_ofst)];
const _: [(); 172] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_proc_ctx_size)];
const _: [(); 176] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_hdr_proc_ctx_size_ddr)];
const _: [(); 180] = [(); core::mem::offset_of!(ipa3_mem_partition, nat_tbl_ofst)];
const _: [(); 184] = [(); core::mem::offset_of!(ipa3_mem_partition, nat_tbl_size)];
const _: [(); 188] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_comp_decomp_ofst)];
const _: [(); 192] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_comp_decomp_size)];
const _: [(); 196] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_ofst)];
const _: [(); 200] = [(); core::mem::offset_of!(ipa3_mem_partition, modem_size)];
const _: [(); 204] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_flt_hash_ofst)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_flt_hash_size)];
const _: [(); 212] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_flt_nhash_ofst)];
const _: [(); 216] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_flt_nhash_size)];
const _: [(); 220] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_flt_hash_ofst)];
const _: [(); 224] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_flt_hash_size)];
const _: [(); 228] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_flt_nhash_ofst)];
const _: [(); 232] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_flt_nhash_size)];
const _: [(); 236] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_info_ofst)];
const _: [(); 240] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_info_size)];
const _: [(); 244] = [(); core::mem::offset_of!(ipa3_mem_partition, end_ofst)];
const _: [(); 248] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_rt_hash_ofst)];
const _: [(); 252] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_rt_hash_size)];
const _: [(); 256] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_rt_nhash_ofst)];
const _: [(); 260] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v4_rt_nhash_size)];
const _: [(); 264] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_rt_hash_ofst)];
const _: [(); 268] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_rt_hash_size)];
const _: [(); 272] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_rt_nhash_ofst)];
const _: [(); 276] = [(); core::mem::offset_of!(ipa3_mem_partition, apps_v6_rt_nhash_size)];
const _: [(); 280] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_descriptor_ram_ofst)];
const _: [(); 284] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_descriptor_ram_size)];
const _: [(); 288] = [(); core::mem::offset_of!(ipa3_mem_partition, pdn_config_ofst)];
const _: [(); 292] = [(); core::mem::offset_of!(ipa3_mem_partition, pdn_config_size)];
const _: [(); 296] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_quota_q6_ofst)];
const _: [(); 300] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_quota_q6_size)];
const _: [(); 304] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_quota_ap_ofst)];
const _: [(); 308] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_quota_ap_size)];
const _: [(); 312] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_tethering_ofst)];
const _: [(); 316] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_tethering_size)];
const _: [(); 320] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_fnr_ofst)];
const _: [(); 324] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_fnr_size)];
const _: [(); 328] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_ofst)];
const _: [(); 332] = [(); core::mem::offset_of!(ipa3_mem_partition, uc_size)];
const _: [(); 336] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_flt_v4_ofst)];
const _: [(); 340] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_flt_v4_size)];
const _: [(); 344] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_flt_v6_ofst)];
const _: [(); 348] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_flt_v6_size)];
const _: [(); 352] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_rt_v4_ofst)];
const _: [(); 356] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_rt_v4_size)];
const _: [(); 360] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_rt_v6_ofst)];
const _: [(); 364] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_rt_v6_size)];
const _: [(); 368] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_drop_ofst)];
const _: [(); 372] = [(); core::mem::offset_of!(ipa3_mem_partition, stats_drop_size)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_mhip_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_mhip_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_mhip_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_mhip_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_mhip_ctx, dbg_stats)];

// module-local | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_nat_ipv6ct_common_mem {
    pub name: [u8; 15], // offset=0
    _pad_0: [u8; 1],
    pub lock: mutex, // offset=16
    pub class: *mut class, // offset=40
    pub dev: *mut device, // offset=48
    pub cdev: cdev, // offset=56
    pub dev_num: u32, // offset=160
    pub is_nat_mem: bool, // offset=164
    pub is_ipv6ct_mem: bool, // offset=165
    pub is_dev_init: bool, // offset=166
    pub is_hw_init: bool, // offset=167
    pub is_mapped: bool, // offset=168
    _pad_1: [u8; 3],
    pub phys_mem_size: u32, // offset=172
    pub phys_mem_ofst: u32, // offset=176
    _pad_2: [u8; 4],
    pub table_alloc_size: u64, // offset=184
    pub vaddr: *mut core::ffi::c_void, // offset=192
    pub dma_handle: u64, // offset=200
    pub base_address: *mut core::ffi::c_void, // offset=208
    pub base_table_addr: *mut u8, // offset=216
    pub expansion_table_addr: *mut u8, // offset=224
    pub table_entries: u32, // offset=232
    pub expn_table_entries: u32, // offset=236
    pub tmp_mem: *mut ipa3_nat_ipv6ct_tmp_mem, // offset=240
}
unsafe impl Sync for ipa3_nat_ipv6ct_common_mem {}
const _: [(); 248] = [(); core::mem::size_of::<ipa3_nat_ipv6ct_common_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_nat_ipv6ct_common_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, name)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, lock)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, class)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, dev)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, cdev)];
const _: [(); 160] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, dev_num)];
const _: [(); 164] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, is_nat_mem)];
const _: [(); 165] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, is_ipv6ct_mem)];
const _: [(); 166] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, is_dev_init)];
const _: [(); 167] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, is_hw_init)];
const _: [(); 168] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, is_mapped)];
const _: [(); 172] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, phys_mem_size)];
const _: [(); 176] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, phys_mem_ofst)];
const _: [(); 184] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, table_alloc_size)];
const _: [(); 192] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, vaddr)];
const _: [(); 200] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, dma_handle)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, base_address)];
const _: [(); 216] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, base_table_addr)];
const _: [(); 224] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, expansion_table_addr)];
const _: [(); 232] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, table_entries)];
const _: [(); 236] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, expn_table_entries)];
const _: [(); 240] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_common_mem, tmp_mem)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_nat_ipv6ct_tmp_mem {
    pub vaddr: *mut core::ffi::c_void, // offset=0
    pub dma_handle: u64, // offset=8
}
unsafe impl Sync for ipa3_nat_ipv6ct_tmp_mem {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_nat_ipv6ct_tmp_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_nat_ipv6ct_tmp_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_tmp_mem, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_nat_ipv6ct_tmp_mem, dma_handle)];

// module-local | clang sizeof=496 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_nat_mem {
    pub dev: ipa3_nat_ipv6ct_common_mem, // offset=0
    pub public_ip_addr: u32, // offset=248
    _pad_0: [u8; 4],
    pub pdn_mem: ipa_mem_buffer, // offset=256
    pub is_tmp_mem_allocated: bool, // offset=280
    _pad_1: [u8; 3],
    pub last_alloc_loc: u32, // offset=284
    pub active_table: u32, // offset=288
    pub switch2ddr_cnt: u32, // offset=292
    pub switch2sram_cnt: u32, // offset=296
    pub ddr_in_use: bool, // offset=300
    pub sram_in_use: bool, // offset=301
    _pad_2: [u8; 2],
    pub mem_loc: [ipa3_nat_mem_loc_data; 2], // offset=304
}
unsafe impl Sync for ipa3_nat_mem {}
const _: [(); 496] = [(); core::mem::size_of::<ipa3_nat_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_nat_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_nat_mem, dev)];
const _: [(); 248] = [(); core::mem::offset_of!(ipa3_nat_mem, public_ip_addr)];
const _: [(); 256] = [(); core::mem::offset_of!(ipa3_nat_mem, pdn_mem)];
const _: [(); 280] = [(); core::mem::offset_of!(ipa3_nat_mem, is_tmp_mem_allocated)];
const _: [(); 284] = [(); core::mem::offset_of!(ipa3_nat_mem, last_alloc_loc)];
const _: [(); 288] = [(); core::mem::offset_of!(ipa3_nat_mem, active_table)];
const _: [(); 292] = [(); core::mem::offset_of!(ipa3_nat_mem, switch2ddr_cnt)];
const _: [(); 296] = [(); core::mem::offset_of!(ipa3_nat_mem, switch2sram_cnt)];
const _: [(); 300] = [(); core::mem::offset_of!(ipa3_nat_mem, ddr_in_use)];
const _: [(); 301] = [(); core::mem::offset_of!(ipa3_nat_mem, sram_in_use)];
const _: [(); 304] = [(); core::mem::offset_of!(ipa3_nat_mem, mem_loc)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_nat_mem_loc_data {
    pub is_mapped: bool, // offset=0
    _pad_0: [u8; 7],
    pub io_vaddr: *mut core::ffi::c_void, // offset=8
    pub vaddr: *mut core::ffi::c_void, // offset=16
    pub dma_handle: u64, // offset=24
    pub phys_addr: u64, // offset=32
    pub table_alloc_size: u64, // offset=40
    pub table_entries: u32, // offset=48
    pub expn_table_entries: u32, // offset=52
    pub base_address: *mut core::ffi::c_void, // offset=56
    pub base_table_addr: *mut u8, // offset=64
    pub expansion_table_addr: *mut u8, // offset=72
    pub index_table_addr: *mut u8, // offset=80
    pub index_table_expansion_addr: *mut u8, // offset=88
}
unsafe impl Sync for ipa3_nat_mem_loc_data {}
const _: [(); 96] = [(); core::mem::size_of::<ipa3_nat_mem_loc_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_nat_mem_loc_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, is_mapped)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, io_vaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, vaddr)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, dma_handle)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, phys_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, table_alloc_size)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, table_entries)];
const _: [(); 52] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, expn_table_entries)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, base_address)];
const _: [(); 64] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, base_table_addr)];
const _: [(); 72] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, expansion_table_addr)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, index_table_addr)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_nat_mem_loc_data, index_table_expansion_addr)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_ntn_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_ntn_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_ntn_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_ntn_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_ntn_ctx, dbg_stats)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_page_recycle_stats {
    pub total_replenished: u64, // offset=0
    pub page_recycled: u64, // offset=8
    pub tmp_alloc: u64, // offset=16
}
unsafe impl Sync for ipa3_page_recycle_stats {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_page_recycle_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_page_recycle_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_page_recycle_stats, total_replenished)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_page_recycle_stats, page_recycled)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_page_recycle_stats, tmp_alloc)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_page_repl_ctx {
    pub page_repl_head: list_head, // offset=0
    pub capacity: u32, // offset=16
    pub pending: atomic_t, // offset=20
}
unsafe impl Sync for ipa3_page_repl_ctx {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_page_repl_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_page_repl_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_page_repl_ctx, page_repl_head)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_page_repl_ctx, capacity)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_page_repl_ctx, pending)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_pc_mbox_data {
    pub mbox_client: mbox_client, // offset=0
    pub mbox: *mut mbox_chan, // offset=56
}
unsafe impl Sync for ipa3_pc_mbox_data {}
const _: [(); 64] = [(); core::mem::size_of::<ipa3_pc_mbox_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_pc_mbox_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_pc_mbox_data, mbox_client)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_pc_mbox_data, mbox)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_repl_ctx {
    pub cache: *mut *mut ipa3_rx_pkt_wrapper, // offset=0
    pub head_idx: atomic_t, // offset=8
    pub tail_idx: atomic_t, // offset=12
    pub capacity: u32, // offset=16
    pub pending: atomic_t, // offset=20
}
unsafe impl Sync for ipa3_repl_ctx {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_repl_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_repl_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_repl_ctx, cache)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_repl_ctx, head_idx)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_repl_ctx, tail_idx)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_repl_ctx, capacity)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_repl_ctx, pending)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_rt_tbl_set {
    pub head_rt_tbl_list: list_head, // offset=0
    pub tbl_cnt: u32, // offset=16
    _pad_0: [u8; 4],
    pub rule_ids: idr, // offset=24
}
unsafe impl Sync for ipa3_rt_tbl_set {}
const _: [(); 48] = [(); core::mem::size_of::<ipa3_rt_tbl_set>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_rt_tbl_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_rt_tbl_set, head_rt_tbl_list)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_rt_tbl_set, tbl_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_rt_tbl_set, rule_ids)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_rtk_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_rtk_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_rtk_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_rtk_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_rtk_ctx, dbg_stats)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_rx_pkt_wrapper {
    pub link: list_head, // offset=0
    _pad_0: [u8; 24],
    pub len: u32, // offset=40
    pub data_len: u32, // offset=44
    pub work: work_struct, // offset=48
    pub sys: *mut ipa3_sys_context, // offset=80
}
unsafe impl Sync for ipa3_rx_pkt_wrapper {}
const _: [(); 88] = [(); core::mem::size_of::<ipa3_rx_pkt_wrapper>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_rx_pkt_wrapper>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_rx_pkt_wrapper, link)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_rx_pkt_wrapper, len)];
const _: [(); 44] = [(); core::mem::offset_of!(ipa3_rx_pkt_wrapper, data_len)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_rx_pkt_wrapper, work)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_rx_pkt_wrapper, sys)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_smp2p_info {
    pub out_base_id: u32, // offset=0
    pub in_base_id: u32, // offset=4
    pub ipa_clk_on: bool, // offset=8
    pub res_sent: bool, // offset=9
    _pad_0: [u8; 2],
    pub smem_bit: u32, // offset=12
    pub smem_state: *mut qcom_smem_state, // offset=16
}
unsafe impl Sync for ipa3_smp2p_info {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_smp2p_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_smp2p_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_smp2p_info, out_base_id)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_smp2p_info, in_base_id)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_smp2p_info, ipa_clk_on)];
const _: [(); 9] = [(); core::mem::offset_of!(ipa3_smp2p_info, res_sent)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_smp2p_info, smem_bit)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_smp2p_info, smem_state)];

// module-local | clang sizeof=1840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_stats {
    pub tx_sw_pkts: u32, // offset=0
    pub tx_hw_pkts: u32, // offset=4
    pub rx_pkts: u32, // offset=8
    pub rx_excp_pkts: [u32; 15], // offset=12
    pub rx_repl_repost: u32, // offset=72
    pub tx_pkts_compl: u32, // offset=76
    pub rx_q_len: u32, // offset=80
    pub msg_w: [u32; 58], // offset=84
    pub msg_r: [u32; 58], // offset=316
    pub stat_compl: u32, // offset=548
    pub aggr_close: u32, // offset=552
    pub wan_aggr_close: u32, // offset=556
    pub wan_rx_empty: u32, // offset=560
    pub wan_rx_empty_coal: u32, // offset=564
    pub wan_repl_rx_empty: u32, // offset=568
    pub rmnet_ll_rx_empty: u32, // offset=572
    pub rmnet_ll_repl_rx_empty: u32, // offset=576
    pub lan_rx_empty: u32, // offset=580
    pub lan_rx_empty_coal: u32, // offset=584
    pub lan_repl_rx_empty: u32, // offset=588
    pub low_lat_rx_empty: u32, // offset=592
    pub low_lat_repl_rx_empty: u32, // offset=596
    pub flow_enable: u32, // offset=600
    pub flow_disable: u32, // offset=604
    pub tx_non_linear: u32, // offset=608
    pub rx_page_drop_cnt: u32, // offset=612
    pub lower_order: u64, // offset=616
    pub pipe_setup_fail_cnt: u32, // offset=624
    _pad_0: [u8; 4],
    pub page_recycle_stats: [ipa3_page_recycle_stats; 3], // offset=632
    pub cache_recycle_stats: [ipa3_cache_recycle_stats; 3], // offset=704
    pub page_recycle_cnt: [[u64; 30]; 3], // offset=776
    pub num_buff_above_thresh_for_def_pipe_notified: atomic_t, // offset=1496
    pub num_buff_above_thresh_for_coal_pipe_notified: atomic_t, // offset=1500
    pub num_buff_below_thresh_for_def_pipe_notified: atomic_t, // offset=1504
    pub num_buff_below_thresh_for_coal_pipe_notified: atomic_t, // offset=1508
    pub num_buff_above_thresh_for_ll_pipe_notified: atomic_t, // offset=1512
    pub num_buff_below_thresh_for_ll_pipe_notified: atomic_t, // offset=1516
    pub num_free_page_task_scheduled: atomic_t, // offset=1520
    _pad_1: [u8; 4],
    pub coal: lan_coal_stats, // offset=1528
    pub num_sort_tasklet_sched: [u64; 3], // offset=1776
    pub num_of_times_wq_reschd: u64, // offset=1800
    pub page_recycle_cnt_in_tasklet: u64, // offset=1808
    pub ttl_cnt: u32, // offset=1816
    _pad_2: [u8; 4],
    pub ssr_mem_alloc_atomic: u64, // offset=1824
    pub ssr_mem_alloc_non_atomic: u64, // offset=1832
}
unsafe impl Sync for ipa3_stats {}
const _: [(); 1840] = [(); core::mem::size_of::<ipa3_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_stats, tx_sw_pkts)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_stats, tx_hw_pkts)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_stats, rx_pkts)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_stats, rx_excp_pkts)];
const _: [(); 72] = [(); core::mem::offset_of!(ipa3_stats, rx_repl_repost)];
const _: [(); 76] = [(); core::mem::offset_of!(ipa3_stats, tx_pkts_compl)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_stats, rx_q_len)];
const _: [(); 84] = [(); core::mem::offset_of!(ipa3_stats, msg_w)];
const _: [(); 316] = [(); core::mem::offset_of!(ipa3_stats, msg_r)];
const _: [(); 548] = [(); core::mem::offset_of!(ipa3_stats, stat_compl)];
const _: [(); 552] = [(); core::mem::offset_of!(ipa3_stats, aggr_close)];
const _: [(); 556] = [(); core::mem::offset_of!(ipa3_stats, wan_aggr_close)];
const _: [(); 560] = [(); core::mem::offset_of!(ipa3_stats, wan_rx_empty)];
const _: [(); 564] = [(); core::mem::offset_of!(ipa3_stats, wan_rx_empty_coal)];
const _: [(); 568] = [(); core::mem::offset_of!(ipa3_stats, wan_repl_rx_empty)];
const _: [(); 572] = [(); core::mem::offset_of!(ipa3_stats, rmnet_ll_rx_empty)];
const _: [(); 576] = [(); core::mem::offset_of!(ipa3_stats, rmnet_ll_repl_rx_empty)];
const _: [(); 580] = [(); core::mem::offset_of!(ipa3_stats, lan_rx_empty)];
const _: [(); 584] = [(); core::mem::offset_of!(ipa3_stats, lan_rx_empty_coal)];
const _: [(); 588] = [(); core::mem::offset_of!(ipa3_stats, lan_repl_rx_empty)];
const _: [(); 592] = [(); core::mem::offset_of!(ipa3_stats, low_lat_rx_empty)];
const _: [(); 596] = [(); core::mem::offset_of!(ipa3_stats, low_lat_repl_rx_empty)];
const _: [(); 600] = [(); core::mem::offset_of!(ipa3_stats, flow_enable)];
const _: [(); 604] = [(); core::mem::offset_of!(ipa3_stats, flow_disable)];
const _: [(); 608] = [(); core::mem::offset_of!(ipa3_stats, tx_non_linear)];
const _: [(); 612] = [(); core::mem::offset_of!(ipa3_stats, rx_page_drop_cnt)];
const _: [(); 616] = [(); core::mem::offset_of!(ipa3_stats, lower_order)];
const _: [(); 624] = [(); core::mem::offset_of!(ipa3_stats, pipe_setup_fail_cnt)];
const _: [(); 632] = [(); core::mem::offset_of!(ipa3_stats, page_recycle_stats)];
const _: [(); 704] = [(); core::mem::offset_of!(ipa3_stats, cache_recycle_stats)];
const _: [(); 776] = [(); core::mem::offset_of!(ipa3_stats, page_recycle_cnt)];
const _: [(); 1496] = [(); core::mem::offset_of!(ipa3_stats, num_buff_above_thresh_for_def_pipe_notified)];
const _: [(); 1500] = [(); core::mem::offset_of!(ipa3_stats, num_buff_above_thresh_for_coal_pipe_notified)];
const _: [(); 1504] = [(); core::mem::offset_of!(ipa3_stats, num_buff_below_thresh_for_def_pipe_notified)];
const _: [(); 1508] = [(); core::mem::offset_of!(ipa3_stats, num_buff_below_thresh_for_coal_pipe_notified)];
const _: [(); 1512] = [(); core::mem::offset_of!(ipa3_stats, num_buff_above_thresh_for_ll_pipe_notified)];
const _: [(); 1516] = [(); core::mem::offset_of!(ipa3_stats, num_buff_below_thresh_for_ll_pipe_notified)];
const _: [(); 1520] = [(); core::mem::offset_of!(ipa3_stats, num_free_page_task_scheduled)];
const _: [(); 1528] = [(); core::mem::offset_of!(ipa3_stats, coal)];
const _: [(); 1776] = [(); core::mem::offset_of!(ipa3_stats, num_sort_tasklet_sched)];
const _: [(); 1800] = [(); core::mem::offset_of!(ipa3_stats, num_of_times_wq_reschd)];
const _: [(); 1808] = [(); core::mem::offset_of!(ipa3_stats, page_recycle_cnt_in_tasklet)];
const _: [(); 1816] = [(); core::mem::offset_of!(ipa3_stats, ttl_cnt)];
const _: [(); 1824] = [(); core::mem::offset_of!(ipa3_stats, ssr_mem_alloc_atomic)];
const _: [(); 1832] = [(); core::mem::offset_of!(ipa3_stats, ssr_mem_alloc_non_atomic)];

// module-local | clang sizeof=2888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_status_stats {
    pub status: [ipahal_pkt_status; 30], // offset=0
    pub curr: u32, // offset=2880
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa3_status_stats {}
const _: [(); 2888] = [(); core::mem::size_of::<ipa3_status_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_status_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_status_stats, status)];
const _: [(); 2880] = [(); core::mem::offset_of!(ipa3_status_stats, curr)];

// module-local | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_sys_context {
    pub len: u32, // offset=0
    pub curr_polling_state: atomic_t, // offset=4
    pub workqueue_flushed: atomic_t, // offset=8
    _pad_0: [u8; 4],
    pub switch_to_intr_work: delayed_work, // offset=16
    pub policy: u32, // offset=104
    pub use_comm_evt_ring: bool, // offset=108
    pub nop_pending: bool, // offset=109
    _pad_1: [u8; 2],
    pub pyld_hdlr: Option<unsafe extern "C" fn(*mut sk_buff, *mut ipa3_sys_context) -> i32>, // offset=112
    pub get_skb: Option<unsafe extern "C" fn(u32, u32) -> *mut sk_buff>, // offset=120
    pub free_skb: Option<unsafe extern "C" fn(*mut sk_buff)>, // offset=128
    pub free_rx_wrapper: Option<unsafe extern "C" fn(*mut ipa3_rx_pkt_wrapper)>, // offset=136
    pub rx_buff_sz: u32, // offset=144
    pub rx_pool_sz: u32, // offset=148
    pub prev_skb: *mut sk_buff, // offset=152
    pub len_rem: u32, // offset=160
    pub len_pad: u32, // offset=164
    pub len_partial: u32, // offset=168
    pub drop_packet: bool, // offset=172
    _pad_2: [u8; 3],
    pub work: work_struct, // offset=176
    pub replenish_rx_work: delayed_work, // offset=208
    pub repl_work: work_struct, // offset=296
    pub repl_hdlr: Option<unsafe extern "C" fn(*mut ipa3_sys_context)>, // offset=328
    pub repl: *mut ipa3_repl_ctx, // offset=336
    pub pkt_sent: u32, // offset=344
    _pad_3: [u8; 4],
    pub napi_obj: *mut napi_struct, // offset=352
    pub pending_pkts: [list_head; 17], // offset=360
    pub xmit_eot_cnt: atomic_t, // offset=632
    _pad_4: [u8; 4],
    pub tasklet: tasklet_struct, // offset=640
    pub skip_eot: bool, // offset=680
    _pad_5: [u8; 3],
    pub eob_drop_cnt: u32, // offset=684
    pub napi_tx: napi_struct, // offset=688
    pub napi_rx: napi_struct, // offset=1200
    pub tx_poll: bool, // offset=1712
    pub napi_tx_enable: bool, // offset=1713
    _pad_6: [u8; 2],
    pub in_napi_context: atomic_t, // offset=1716
    pub int_modt: u32, // offset=1720
    pub int_modc: u32, // offset=1724
    pub buff_size: u32, // offset=1728
    pub page_order: u32, // offset=1732
    pub ext_ioctl_v2: bool, // offset=1736
    pub common_buff_pool: bool, // offset=1737
    _pad_7: [u8; 2],
    pub page_avilable: atomic_t, // offset=1740
    pub napi_sort_page_thrshld_cnt: u32, // offset=1744
    _pad_8: [u8; 4],
    pub ep: *mut ipa3_ep_context, // offset=1752
    pub head_desc_list: list_head, // offset=1760
    pub rcycl_list: list_head, // offset=1776
    pub avail_tx_wrapper_list: list_head, // offset=1792
    pub avail_tx_wrapper: u32, // offset=1808
    pub spinlock: spinlock, // offset=1812
    pub db_timer: hrtimer, // offset=1816
    pub wq: *mut workqueue_struct, // offset=1896
    pub repl_wq: *mut workqueue_struct, // offset=1904
    pub status_stat: *mut ipa3_status_stats, // offset=1912
    pub pm_hdl: u32, // offset=1920
    _pad_9: [u8; 4],
    pub page_recycle_repl: *mut ipa3_page_repl_ctx, // offset=1928
    pub freepage_wq: *mut workqueue_struct, // offset=1936
    pub freepage_work: delayed_work, // offset=1944
    pub tasklet_find_freepage: tasklet_struct, // offset=2032
    pub common_sys: *mut ipa3_sys_context, // offset=2072
}
unsafe impl Sync for ipa3_sys_context {}
const _: [(); 2080] = [(); core::mem::size_of::<ipa3_sys_context>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_sys_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_sys_context, len)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_sys_context, curr_polling_state)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_sys_context, workqueue_flushed)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_sys_context, switch_to_intr_work)];
const _: [(); 104] = [(); core::mem::offset_of!(ipa3_sys_context, policy)];
const _: [(); 108] = [(); core::mem::offset_of!(ipa3_sys_context, use_comm_evt_ring)];
const _: [(); 109] = [(); core::mem::offset_of!(ipa3_sys_context, nop_pending)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_sys_context, pyld_hdlr)];
const _: [(); 120] = [(); core::mem::offset_of!(ipa3_sys_context, get_skb)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa3_sys_context, free_skb)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_sys_context, free_rx_wrapper)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_sys_context, rx_buff_sz)];
const _: [(); 148] = [(); core::mem::offset_of!(ipa3_sys_context, rx_pool_sz)];
const _: [(); 152] = [(); core::mem::offset_of!(ipa3_sys_context, prev_skb)];
const _: [(); 160] = [(); core::mem::offset_of!(ipa3_sys_context, len_rem)];
const _: [(); 164] = [(); core::mem::offset_of!(ipa3_sys_context, len_pad)];
const _: [(); 168] = [(); core::mem::offset_of!(ipa3_sys_context, len_partial)];
const _: [(); 172] = [(); core::mem::offset_of!(ipa3_sys_context, drop_packet)];
const _: [(); 176] = [(); core::mem::offset_of!(ipa3_sys_context, work)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa3_sys_context, replenish_rx_work)];
const _: [(); 296] = [(); core::mem::offset_of!(ipa3_sys_context, repl_work)];
const _: [(); 328] = [(); core::mem::offset_of!(ipa3_sys_context, repl_hdlr)];
const _: [(); 336] = [(); core::mem::offset_of!(ipa3_sys_context, repl)];
const _: [(); 344] = [(); core::mem::offset_of!(ipa3_sys_context, pkt_sent)];
const _: [(); 352] = [(); core::mem::offset_of!(ipa3_sys_context, napi_obj)];
const _: [(); 360] = [(); core::mem::offset_of!(ipa3_sys_context, pending_pkts)];
const _: [(); 632] = [(); core::mem::offset_of!(ipa3_sys_context, xmit_eot_cnt)];
const _: [(); 640] = [(); core::mem::offset_of!(ipa3_sys_context, tasklet)];
const _: [(); 680] = [(); core::mem::offset_of!(ipa3_sys_context, skip_eot)];
const _: [(); 684] = [(); core::mem::offset_of!(ipa3_sys_context, eob_drop_cnt)];
const _: [(); 688] = [(); core::mem::offset_of!(ipa3_sys_context, napi_tx)];
const _: [(); 1200] = [(); core::mem::offset_of!(ipa3_sys_context, napi_rx)];
const _: [(); 1712] = [(); core::mem::offset_of!(ipa3_sys_context, tx_poll)];
const _: [(); 1713] = [(); core::mem::offset_of!(ipa3_sys_context, napi_tx_enable)];
const _: [(); 1716] = [(); core::mem::offset_of!(ipa3_sys_context, in_napi_context)];
const _: [(); 1720] = [(); core::mem::offset_of!(ipa3_sys_context, int_modt)];
const _: [(); 1724] = [(); core::mem::offset_of!(ipa3_sys_context, int_modc)];
const _: [(); 1728] = [(); core::mem::offset_of!(ipa3_sys_context, buff_size)];
const _: [(); 1732] = [(); core::mem::offset_of!(ipa3_sys_context, page_order)];
const _: [(); 1736] = [(); core::mem::offset_of!(ipa3_sys_context, ext_ioctl_v2)];
const _: [(); 1737] = [(); core::mem::offset_of!(ipa3_sys_context, common_buff_pool)];
const _: [(); 1740] = [(); core::mem::offset_of!(ipa3_sys_context, page_avilable)];
const _: [(); 1744] = [(); core::mem::offset_of!(ipa3_sys_context, napi_sort_page_thrshld_cnt)];
const _: [(); 1752] = [(); core::mem::offset_of!(ipa3_sys_context, ep)];
const _: [(); 1760] = [(); core::mem::offset_of!(ipa3_sys_context, head_desc_list)];
const _: [(); 1776] = [(); core::mem::offset_of!(ipa3_sys_context, rcycl_list)];
const _: [(); 1792] = [(); core::mem::offset_of!(ipa3_sys_context, avail_tx_wrapper_list)];
const _: [(); 1808] = [(); core::mem::offset_of!(ipa3_sys_context, avail_tx_wrapper)];
const _: [(); 1812] = [(); core::mem::offset_of!(ipa3_sys_context, spinlock)];
const _: [(); 1816] = [(); core::mem::offset_of!(ipa3_sys_context, db_timer)];
const _: [(); 1896] = [(); core::mem::offset_of!(ipa3_sys_context, wq)];
const _: [(); 1904] = [(); core::mem::offset_of!(ipa3_sys_context, repl_wq)];
const _: [(); 1912] = [(); core::mem::offset_of!(ipa3_sys_context, status_stat)];
const _: [(); 1920] = [(); core::mem::offset_of!(ipa3_sys_context, pm_hdl)];
const _: [(); 1928] = [(); core::mem::offset_of!(ipa3_sys_context, page_recycle_repl)];
const _: [(); 1936] = [(); core::mem::offset_of!(ipa3_sys_context, freepage_wq)];
const _: [(); 1944] = [(); core::mem::offset_of!(ipa3_sys_context, freepage_work)];
const _: [(); 2032] = [(); core::mem::offset_of!(ipa3_sys_context, tasklet_find_freepage)];
const _: [(); 2072] = [(); core::mem::offset_of!(ipa3_sys_context, common_sys)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_transport_pm {
    pub dec_clients: atomic_t, // offset=0
    pub eot_activity: atomic_t, // offset=4
    pub transport_pm_mutex: mutex, // offset=8
}
unsafe impl Sync for ipa3_transport_pm {}
const _: [(); 32] = [(); core::mem::size_of::<ipa3_transport_pm>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_transport_pm>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_transport_pm, dec_clients)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_transport_pm, eot_activity)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_transport_pm, transport_pm_mutex)];

// module-local | clang sizeof=8440 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_uc_ctx {
    pub uc_inited: bool, // offset=0
    pub uc_loaded: bool, // offset=1
    pub uc_failed: bool, // offset=2
    pub uc_holb_enabled: bool, // offset=3
    _pad_0: [u8; 4],
    pub uc_lock: mutex, // offset=8
    pub uc_spinlock: spinlock, // offset=32
    _pad_1: [u8; 4],
    pub uc_completion: completion, // offset=40
    pub uc_sram_mmio: *mut IpaHwSharedMemCommonMapping_t, // offset=72
    pub uc_event_top_mmio: *mut IpaHwEventLogInfoData_t, // offset=80
    pub uc_event_top_ofst: u32, // offset=88
    pub pending_cmd: u32, // offset=92
    pub uc_status: u32, // offset=96
    pub uc_error_type: u32, // offset=100
    pub uc_error_timestamp: u32, // offset=104
    _pad_2: [u8; 4],
    pub rdy_ring_base_pa: u64, // offset=112
    pub rdy_ring_rp_pa: u64, // offset=120
    pub rdy_ring_size: u32, // offset=128
    _pad_3: [u8; 4],
    pub rdy_comp_ring_base_pa: u64, // offset=136
    pub rdy_comp_ring_wp_pa: u64, // offset=144
    pub rdy_comp_ring_size: u32, // offset=152
    _pad_4: [u8; 4],
    pub rdy_ring_rp_va: *mut u32, // offset=160
    pub rdy_comp_ring_wp_va: *mut u32, // offset=168
    pub uc_event_ring_valid: bool, // offset=176
    _pad_5: [u8; 7],
    pub event_ring: ipa_mem_buffer, // offset=184
    pub ering_wp_local: u32, // offset=208
    pub ering_rp_local: u32, // offset=212
    pub ering_wp: u32, // offset=216
    pub ering_rp: u32, // offset=220
    pub ipa_use_uc_holb_monitor: bool, // offset=224
    _pad_6: [u8; 7],
    pub holb_monitor: ipa_holb_monitor, // offset=232
}
unsafe impl Sync for ipa3_uc_ctx {}
const _: [(); 8440] = [(); core::mem::size_of::<ipa3_uc_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_uc_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_inited)];
const _: [(); 1] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_loaded)];
const _: [(); 2] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_failed)];
const _: [(); 3] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_holb_enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_lock)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_spinlock)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_completion)];
const _: [(); 72] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_sram_mmio)];
const _: [(); 80] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_event_top_mmio)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_event_top_ofst)];
const _: [(); 92] = [(); core::mem::offset_of!(ipa3_uc_ctx, pending_cmd)];
const _: [(); 96] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_status)];
const _: [(); 100] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_error_type)];
const _: [(); 104] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_error_timestamp)];
const _: [(); 112] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_ring_base_pa)];
const _: [(); 120] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_ring_rp_pa)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_ring_size)];
const _: [(); 136] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_comp_ring_base_pa)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_comp_ring_wp_pa)];
const _: [(); 152] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_comp_ring_size)];
const _: [(); 160] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_ring_rp_va)];
const _: [(); 168] = [(); core::mem::offset_of!(ipa3_uc_ctx, rdy_comp_ring_wp_va)];
const _: [(); 176] = [(); core::mem::offset_of!(ipa3_uc_ctx, uc_event_ring_valid)];
const _: [(); 184] = [(); core::mem::offset_of!(ipa3_uc_ctx, event_ring)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa3_uc_ctx, ering_wp_local)];
const _: [(); 212] = [(); core::mem::offset_of!(ipa3_uc_ctx, ering_rp_local)];
const _: [(); 216] = [(); core::mem::offset_of!(ipa3_uc_ctx, ering_wp)];
const _: [(); 220] = [(); core::mem::offset_of!(ipa3_uc_ctx, ering_rp)];
const _: [(); 224] = [(); core::mem::offset_of!(ipa3_uc_ctx, ipa_use_uc_holb_monitor)];
const _: [(); 232] = [(); core::mem::offset_of!(ipa3_uc_ctx, holb_monitor)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_uc_dbg_stats {
    pub uc_dbg_stats_ofst: u32, // offset=0
    pub uc_dbg_stats_size: u16, // offset=4
    _pad_0: [u8; 2],
    pub uc_dbg_stats_mmio: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for ipa3_uc_dbg_stats {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_uc_dbg_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_uc_dbg_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_uc_dbg_stats, uc_dbg_stats_ofst)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_uc_dbg_stats, uc_dbg_stats_size)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_uc_dbg_stats, uc_dbg_stats_mmio)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_uc_ntn_ctx {
    pub ntn_uc_stats_ofst: u32, // offset=0
    _pad_0: [u8; 4],
    pub ntn_uc_stats_mmio: *mut Ipa3HwStatsNTNInfoData_t, // offset=8
    pub r#priv: *mut core::ffi::c_void, // offset=16
    pub uc_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=24
    pub ntn_reg_base_ptr_pa_rd: u64, // offset=32
    pub smmu_mapped: u32, // offset=40
    _pad_1: [u8; 4],
}
unsafe impl Sync for ipa3_uc_ntn_ctx {}
const _: [(); 48] = [(); core::mem::size_of::<ipa3_uc_ntn_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_uc_ntn_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, ntn_uc_stats_ofst)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, ntn_uc_stats_mmio)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, r#priv)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, uc_ready_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, ntn_reg_base_ptr_pa_rd)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_uc_ntn_ctx, smmu_mapped)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_uc_wdi_ctx {
    pub wdi_uc_stats_ofst: u32, // offset=0
    _pad_0: [u8; 4],
    pub wdi_uc_stats_mmio: *mut IpaHwStatsWDIInfoData_t, // offset=8
    pub r#priv: *mut core::ffi::c_void, // offset=16
    pub uc_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=24
    pub stats_notify: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>, // offset=32
}
unsafe impl Sync for ipa3_uc_wdi_ctx {}
const _: [(); 40] = [(); core::mem::size_of::<ipa3_uc_wdi_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_uc_wdi_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_uc_wdi_ctx, wdi_uc_stats_ofst)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_uc_wdi_ctx, wdi_uc_stats_mmio)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_uc_wdi_ctx, r#priv)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_uc_wdi_ctx, uc_ready_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_uc_wdi_ctx, stats_notify)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_uc_wigig_ctx {
    pub r#priv: *mut core::ffi::c_void, // offset=0
    pub uc_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=8
    pub misc_notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=16
}
unsafe impl Sync for ipa3_uc_wigig_ctx {}
const _: [(); 24] = [(); core::mem::size_of::<ipa3_uc_wigig_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_uc_wigig_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_uc_wigig_ctx, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_uc_wigig_ctx, uc_ready_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_uc_wigig_ctx, misc_notify_cb)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_usb_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_usb_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_usb_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_usb_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_usb_ctx, dbg_stats)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_wakelock_ref_cnt {
    pub spinlock: spinlock, // offset=0
    pub cnt: i32, // offset=4
}
unsafe impl Sync for ipa3_wakelock_ref_cnt {}
const _: [(); 8] = [(); core::mem::size_of::<ipa3_wakelock_ref_cnt>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3_wakelock_ref_cnt>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_wakelock_ref_cnt, spinlock)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_wakelock_ref_cnt, cnt)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_wdi2_ctx {
    pub rdy_ring_base_pa: u64, // offset=0
    pub rdy_ring_rp_pa: u64, // offset=8
    pub rdy_ring_size: u32, // offset=16
    _pad_0: [u8; 4],
    pub rdy_comp_ring_base_pa: u64, // offset=24
    pub rdy_comp_ring_wp_pa: u64, // offset=32
    pub rdy_comp_ring_size: u32, // offset=40
    _pad_1: [u8; 4],
    pub rdy_ring_rp_va: *mut u32, // offset=48
    pub rdy_comp_ring_wp_va: *mut u32, // offset=56
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=64
}
unsafe impl Sync for ipa3_wdi2_ctx {}
const _: [(); 80] = [(); core::mem::size_of::<ipa3_wdi2_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_wdi2_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_ring_base_pa)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_ring_rp_pa)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_ring_size)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_comp_ring_base_pa)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_comp_ring_wp_pa)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_comp_ring_size)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_ring_rp_va)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, rdy_comp_ring_wp_va)];
const _: [(); 64] = [(); core::mem::offset_of!(ipa3_wdi2_ctx, dbg_stats)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_wdi3_ctx {
    pub dbg_stats: ipa3_uc_dbg_stats, // offset=0
}
unsafe impl Sync for ipa3_wdi3_ctx {}
const _: [(); 16] = [(); core::mem::size_of::<ipa3_wdi3_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_wdi3_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_wdi3_ctx, dbg_stats)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_wlan_comm_memb {
    pub wlan_spinlock: spinlock, // offset=0
    pub ipa_tx_mul_spinlock: spinlock, // offset=4
    pub wlan_comm_total_cnt: u32, // offset=8
    pub wlan_comm_free_cnt: u32, // offset=12
    pub total_tx_pkts_freed: u32, // offset=16
    _pad_0: [u8; 4],
    pub wlan_comm_desc_list: list_head, // offset=24
    pub active_clnt_cnt: atomic_t, // offset=40
    _pad_1: [u8; 4],
}
unsafe impl Sync for ipa3_wlan_comm_memb {}
const _: [(); 48] = [(); core::mem::size_of::<ipa3_wlan_comm_memb>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_wlan_comm_memb>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, wlan_spinlock)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, ipa_tx_mul_spinlock)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, wlan_comm_total_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, wlan_comm_free_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, total_tx_pkts_freed)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, wlan_comm_desc_list)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa3_wlan_comm_memb, active_clnt_cnt)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_wlan_stats {
    pub rx_pkts_rcvd: u32, // offset=0
    pub rx_pkts_status_rcvd: u32, // offset=4
    pub rx_hd_processed: u32, // offset=8
    pub rx_hd_reply: u32, // offset=12
    pub rx_hd_rcvd: u32, // offset=16
    pub rx_pkt_leak: u32, // offset=20
    pub rx_dp_fail: u32, // offset=24
    pub tx_pkts_rcvd: u32, // offset=28
    pub tx_pkts_sent: u32, // offset=32
    pub tx_pkts_dropped: u32, // offset=36
}
unsafe impl Sync for ipa3_wlan_stats {}
const _: [(); 40] = [(); core::mem::size_of::<ipa3_wlan_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3_wlan_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_pkts_rcvd)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_pkts_status_rcvd)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_hd_processed)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_hd_reply)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_hd_rcvd)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_pkt_leak)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa3_wlan_stats, rx_dp_fail)];
const _: [(); 28] = [(); core::mem::offset_of!(ipa3_wlan_stats, tx_pkts_rcvd)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa3_wlan_stats, tx_pkts_sent)];
const _: [(); 36] = [(); core::mem::offset_of!(ipa3_wlan_stats, tx_pkts_dropped)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3cm_client_info {
    pub client_enum: u32, // offset=0
    pub uplink: bool, // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for ipa3cm_client_info {}
const _: [(); 8] = [(); core::mem::size_of::<ipa3cm_client_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3cm_client_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3cm_client_info, client_enum)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa3cm_client_info, uplink)];

// module-local | clang sizeof=92 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_cne_evt {
    pub wan_msg: ipa_wan_msg, // offset=0
    pub msg_meta: ipa_msg_meta, // offset=88
}
unsafe impl Sync for ipa_cne_evt {}
const _: [(); 92] = [(); core::mem::size_of::<ipa_cne_evt>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_cne_evt>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_cne_evt, wan_msg)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa_cne_evt, msg_meta)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_dma_task_info {
    pub mem: ipa_mem_buffer, // offset=0
    pub cmd_pyld: *mut ipahal_imm_cmd_pyld, // offset=24
}
unsafe impl Sync for ipa_dma_task_info {}
const _: [(); 32] = [(); core::mem::size_of::<ipa_dma_task_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_dma_task_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_dma_task_info, mem)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_dma_task_info, cmd_pyld)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_drop_stats {
    pub drop_packet_cnt: u32, // offset=0
    pub drop_byte_cnt: u32, // offset=4
}
unsafe impl Sync for ipa_drop_stats {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_drop_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_drop_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_drop_stats, drop_packet_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_drop_stats, drop_byte_cnt)];

// module-local | clang sizeof=1072 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_drop_stats_all {
    pub client: [ipa_drop_stats; 134], // offset=0
}
unsafe impl Sync for ipa_drop_stats_all {}
const _: [(); 1072] = [(); core::mem::size_of::<ipa_drop_stats_all>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_drop_stats_all>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_drop_stats_all, client)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg {
    _pad_0: [u8; 192],
}
unsafe impl Sync for ipa_ep_cfg {}
const _: [(); 192] = [(); core::mem::size_of::<ipa_ep_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_ep_cfg>()];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_holb {
    _pad_0: [u8; 16],
}
unsafe impl Sync for ipa_ep_cfg_holb {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_ep_cfg_holb>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_holb>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_eth_client_mapping {
    pub r#type: u32, // offset=0
    pub pipe_id: i32, // offset=4
    pub pipe_hdl: i32, // offset=8
    pub ch_id: i32, // offset=12
    pub valid: bool, // offset=16
    _pad_0: [u8; 3],
}
unsafe impl Sync for ipa_eth_client_mapping {}
const _: [(); 20] = [(); core::mem::size_of::<ipa_eth_client_mapping>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_eth_client_mapping>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_eth_client_mapping, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_eth_client_mapping, pipe_id)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_eth_client_mapping, pipe_hdl)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_eth_client_mapping, ch_id)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_eth_client_mapping, valid)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_flt_rt_counter {
    pub hdl: idr, // offset=0
    pub used_hw: [bool; 120], // offset=24
    pub used_sw: [bool; 8], // offset=144
    pub hdl_lock: spinlock, // offset=152
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa_flt_rt_counter {}
const _: [(); 160] = [(); core::mem::size_of::<ipa_flt_rt_counter>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_flt_rt_counter>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_flt_rt_counter, hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_flt_rt_counter, used_hw)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa_flt_rt_counter, used_sw)];
const _: [(); 152] = [(); core::mem::offset_of!(ipa_flt_rt_counter, hdl_lock)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_fw_load_data {
    pub state: u32, // offset=0
    _pad_0: [u8; 4],
    pub lock: mutex, // offset=8
}
unsafe impl Sync for ipa_fw_load_data {}
const _: [(); 32] = [(); core::mem::size_of::<ipa_fw_load_data>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_fw_load_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_fw_load_data, state)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_fw_load_data, lock)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_gsi_ep_mem_info {
    pub evt_ring_len: u32, // offset=0
    _pad_0: [u8; 4],
    pub evt_ring_base_addr: u64, // offset=8
    pub evt_ring_base_vaddr: *mut core::ffi::c_void, // offset=16
    pub chan_ring_len: u32, // offset=24
    _pad_1: [u8; 4],
    pub chan_ring_base_addr: u64, // offset=32
    pub chan_ring_base_vaddr: *mut core::ffi::c_void, // offset=40
    pub evt_ring_rp_addr: u64, // offset=48
    pub evt_ring_rp_vaddr: *mut core::ffi::c_void, // offset=56
}
unsafe impl Sync for ipa_gsi_ep_mem_info {}
const _: [(); 64] = [(); core::mem::size_of::<ipa_gsi_ep_mem_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_gsi_ep_mem_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, evt_ring_len)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, evt_ring_base_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, evt_ring_base_vaddr)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, chan_ring_len)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, chan_ring_base_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, chan_ring_base_vaddr)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, evt_ring_rp_addr)];
const _: [(); 56] = [(); core::mem::offset_of!(ipa_gsi_ep_mem_info, evt_ring_rp_vaddr)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_holb_events {
    pub qTimerLSB: u32, // offset=0
    pub qTimerMSB: u32, // offset=4
    pub enable: bool, // offset=8
    _pad_0: [u8; 3],
}
unsafe impl Sync for ipa_holb_events {}
const _: [(); 12] = [(); core::mem::size_of::<ipa_holb_events>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_holb_events>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_holb_events, qTimerLSB)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_holb_events, qTimerMSB)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_holb_events, enable)];

// module-local | clang sizeof=8208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_holb_monitor {
    pub num_holb_clients: u32, // offset=0
    pub poll_period: u32, // offset=4
    pub max_cnt_wlan: u32, // offset=8
    pub max_cnt_usb: u32, // offset=12
    pub max_cnt_11ad: u32, // offset=16
    pub client: [ipa_uc_holb_client_info; 30], // offset=20
    _pad_0: [u8; 4],
    pub uc_holb_lock: mutex, // offset=8184
}
unsafe impl Sync for ipa_holb_monitor {}
const _: [(); 8208] = [(); core::mem::size_of::<ipa_holb_monitor>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_holb_monitor>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_holb_monitor, num_holb_clients)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_holb_monitor, poll_period)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_holb_monitor, max_cnt_wlan)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_holb_monitor, max_cnt_usb)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_holb_monitor, max_cnt_11ad)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa_holb_monitor, client)];
const _: [(); 8184] = [(); core::mem::offset_of!(ipa_holb_monitor, uc_holb_lock)];

// module-local | clang sizeof=64984 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hw_stats {
    pub enabled: bool, // offset=0
    _pad_0: [u8; 7],
    pub quota: ipa_hw_stats_quota, // offset=8
    pub teth: ipa_hw_stats_teth, // offset=880
    pub flt_rt: ipa_hw_stats_flt_rt, // offset=63384
    pub drop: ipa_hw_stats_drop, // offset=63896
    pub teth_stats_enabled: bool, // offset=64976
    _pad_1: [u8; 7],
}
unsafe impl Sync for ipa_hw_stats {}
const _: [(); 64984] = [(); core::mem::size_of::<ipa_hw_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_hw_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hw_stats, enabled)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_hw_stats, quota)];
const _: [(); 880] = [(); core::mem::offset_of!(ipa_hw_stats, teth)];
const _: [(); 63384] = [(); core::mem::offset_of!(ipa_hw_stats, flt_rt)];
const _: [(); 63896] = [(); core::mem::offset_of!(ipa_hw_stats, drop)];
const _: [(); 64976] = [(); core::mem::offset_of!(ipa_hw_stats, teth_stats_enabled)];

// module-local | clang sizeof=1080 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hw_stats_drop {
    pub init: ipahal_stats_init_drop, // offset=0
    pub stats: ipa_drop_stats_all, // offset=8
}
unsafe impl Sync for ipa_hw_stats_drop {}
const _: [(); 1080] = [(); core::mem::size_of::<ipa_hw_stats_drop>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_hw_stats_drop>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hw_stats_drop, init)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_hw_stats_drop, stats)];

// module-local | clang sizeof=512 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hw_stats_flt_rt {
    pub flt_v4_init: ipahal_stats_init_flt_rt, // offset=0
    pub flt_v6_init: ipahal_stats_init_flt_rt, // offset=128
    pub rt_v4_init: ipahal_stats_init_flt_rt, // offset=256
    pub rt_v6_init: ipahal_stats_init_flt_rt, // offset=384
}
unsafe impl Sync for ipa_hw_stats_flt_rt {}
const _: [(); 512] = [(); core::mem::size_of::<ipa_hw_stats_flt_rt>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_hw_stats_flt_rt>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hw_stats_flt_rt, flt_v4_init)];
const _: [(); 128] = [(); core::mem::offset_of!(ipa_hw_stats_flt_rt, flt_v6_init)];
const _: [(); 256] = [(); core::mem::offset_of!(ipa_hw_stats_flt_rt, rt_v4_init)];
const _: [(); 384] = [(); core::mem::offset_of!(ipa_hw_stats_flt_rt, rt_v6_init)];

// module-local | clang sizeof=872 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hw_stats_quota {
    pub init: ipahal_stats_init_quota, // offset=0
    pub stats: ipa_quota_stats_all, // offset=8
}
unsafe impl Sync for ipa_hw_stats_quota {}
const _: [(); 872] = [(); core::mem::size_of::<ipa_hw_stats_quota>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_hw_stats_quota>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hw_stats_quota, init)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_hw_stats_quota, stats)];

// module-local | clang sizeof=62504 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hw_stats_teth {
    pub init: ipahal_stats_init_tethering, // offset=0
    pub prod_stats_sum: [ipa_quota_stats_all; 36], // offset=296
    pub prod_stats: [ipa_quota_stats_all; 36], // offset=31400
}
unsafe impl Sync for ipa_hw_stats_teth {}
const _: [(); 62504] = [(); core::mem::size_of::<ipa_hw_stats_teth>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_hw_stats_teth>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hw_stats_teth, init)];
const _: [(); 296] = [(); core::mem::offset_of!(ipa_hw_stats_teth, prod_stats_sum)];
const _: [(); 31400] = [(); core::mem::offset_of!(ipa_hw_stats_teth, prod_stats)];

// kernel-abi | clang sizeof=132 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ipa_ioc_eogre_info {
    _pad_0: [u8; 132],
}
unsafe impl Sync for ipa_ioc_eogre_info {}
const _: [(); 132] = [(); core::mem::size_of::<ipa_ioc_eogre_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_eogre_info>()];

// module-local | clang sizeof=864 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_lnx_pipe_page_recycling_stats {
    pub interval_time_in_ms: u32, // offset=0
    pub default_coal_stats_index: u32, // offset=4
    pub low_lat_stats_index: u32, // offset=8
    pub sequence_id: u32, // offset=12
    pub reserved: u64, // offset=16
    pub rx_channel: [[ipa_lnx_recycling_stats; 5]; 3], // offset=24
}
unsafe impl Sync for ipa_lnx_pipe_page_recycling_stats {}
const _: [(); 864] = [(); core::mem::size_of::<ipa_lnx_pipe_page_recycling_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_lnx_pipe_page_recycling_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, interval_time_in_ms)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, default_coal_stats_index)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, low_lat_stats_index)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, sequence_id)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, reserved)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_lnx_pipe_page_recycling_stats, rx_channel)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_lnx_recycling_stats {
    pub total_cumulative: u64, // offset=0
    pub recycle_cumulative: u64, // offset=8
    pub temp_cumulative: u64, // offset=16
    pub total_diff: u64, // offset=24
    pub recycle_diff: u64, // offset=32
    pub temp_diff: u64, // offset=40
    pub valid: u64, // offset=48
}
unsafe impl Sync for ipa_lnx_recycling_stats {}
const _: [(); 56] = [(); core::mem::size_of::<ipa_lnx_recycling_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_lnx_recycling_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, total_cumulative)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, recycle_cumulative)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, temp_cumulative)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, total_diff)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, recycle_diff)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, temp_diff)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa_lnx_recycling_stats, valid)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipa_mem_buffer {
    _pad_0: [u8; 24],
}
unsafe impl Sync for ipa_mem_buffer {}
const _: [(); 24] = [(); core::mem::size_of::<ipa_mem_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_mem_buffer>()];

// kernel-abi | clang sizeof=4 align=2 packed=false
#[repr(C, align(2))]
#[derive(Copy, Clone)]
pub struct ipa_msg_meta {
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa_msg_meta {}
const _: [(); 4] = [(); core::mem::size_of::<ipa_msg_meta>()];
const _: [(); 2] = [(); core::mem::align_of::<ipa_msg_meta>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_quota_stats {
    pub num_ipv4_bytes: u64, // offset=0
    pub num_ipv6_bytes: u64, // offset=8
    pub num_ipv4_pkts: u32, // offset=16
    pub num_ipv6_pkts: u32, // offset=20
}
unsafe impl Sync for ipa_quota_stats {}
const _: [(); 24] = [(); core::mem::size_of::<ipa_quota_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_quota_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_quota_stats, num_ipv4_bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_quota_stats, num_ipv6_bytes)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_quota_stats, num_ipv4_pkts)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa_quota_stats, num_ipv6_pkts)];

// module-local | clang sizeof=864 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_quota_stats_all {
    pub client: [ipa_quota_stats; 36], // offset=0
}
unsafe impl Sync for ipa_quota_stats_all {}
const _: [(); 864] = [(); core::mem::size_of::<ipa_quota_stats_all>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_quota_stats_all>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_quota_stats_all, client)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipa_tz_unlock_reg_info {
    _pad_0: [u8; 16],
}
unsafe impl Sync for ipa_tz_unlock_reg_info {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_tz_unlock_reg_info>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_tz_unlock_reg_info>()];

// module-local | clang sizeof=272 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_uc_holb_client_info {
    pub gsi_chan_hdl: u16, // offset=0
    _pad_0: [u8; 2],
    pub action_mask: u32, // offset=4
    pub max_stuck_cnt: u32, // offset=8
    pub ee: u8, // offset=12
    pub debugfs_param: bool, // offset=13
    _pad_1: [u8; 2],
    pub state: u32, // offset=16
    pub events: [ipa_holb_events; 20], // offset=20
    pub current_idx: u32, // offset=260
    pub enable_cnt: u32, // offset=264
    pub disable_cnt: u32, // offset=268
}
unsafe impl Sync for ipa_uc_holb_client_info {}
const _: [(); 272] = [(); core::mem::size_of::<ipa_uc_holb_client_info>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_uc_holb_client_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, gsi_chan_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, action_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, max_stuck_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, ee)];
const _: [(); 13] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, debugfs_param)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, state)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, events)];
const _: [(); 260] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, current_idx)];
const _: [(); 264] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, enable_cnt)];
const _: [(); 268] = [(); core::mem::offset_of!(ipa_uc_holb_client_info, disable_cnt)];

// kernel-abi | clang sizeof=88 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ipa_wan_msg {
    _pad_0: [u8; 88],
}
unsafe impl Sync for ipa_wan_msg {}
const _: [(); 88] = [(); core::mem::size_of::<ipa_wan_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_wan_msg>()];

// module-local | clang sizeof=3 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipacm_fnr_info {
    pub valid: bool, // offset=0
    pub hw_counter_offset: u8, // offset=1
    pub sw_counter_offset: u8, // offset=2
}
unsafe impl Sync for ipacm_fnr_info {}
const _: [(); 3] = [(); core::mem::size_of::<ipacm_fnr_info>()];
const _: [(); 1] = [(); core::mem::align_of::<ipacm_fnr_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipacm_fnr_info, valid)];
const _: [(); 1] = [(); core::mem::offset_of!(ipacm_fnr_info, hw_counter_offset)];
const _: [(); 2] = [(); core::mem::offset_of!(ipacm_fnr_info, sw_counter_offset)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_imm_cmd_pyld {
    pub len: u16, // offset=0
    pub opcode: u16, // offset=2
    pub data: [u8; 0], // offset=4
}
unsafe impl Sync for ipahal_imm_cmd_pyld {}
const _: [(); 4] = [(); core::mem::size_of::<ipahal_imm_cmd_pyld>()];
const _: [(); 2] = [(); core::mem::align_of::<ipahal_imm_cmd_pyld>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_imm_cmd_pyld, len)];
const _: [(); 2] = [(); core::mem::offset_of!(ipahal_imm_cmd_pyld, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(ipahal_imm_cmd_pyld, data)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_pkt_status {
    pub tag_info: u64, // offset=0
    pub status_opcode: u32, // offset=8
    pub exception: u32, // offset=12
    pub status_mask: u32, // offset=16
    pub pkt_len: u32, // offset=20
    pub metadata: u32, // offset=24
    pub flt_local: bool, // offset=28
    pub flt_hash: bool, // offset=29
    pub flt_global: bool, // offset=30
    pub flt_ret_hdr: bool, // offset=31
    pub flt_miss: bool, // offset=32
    pub rt_local: bool, // offset=33
    pub rt_hash: bool, // offset=34
    pub ucp: bool, // offset=35
    pub rt_miss: bool, // offset=36
    pub nat_hit: bool, // offset=37
    _pad_0: [u8; 2],
    pub nat_type: u32, // offset=40
    pub time_of_day_ctr: u32, // offset=44
    pub hdr_local: bool, // offset=48
    pub frag_hit: bool, // offset=49
    pub flt_rule_id: u16, // offset=50
    pub rt_rule_id: u16, // offset=52
    pub nat_entry_idx: u16, // offset=54
    pub hdr_offset: u16, // offset=56
    pub endp_src_idx: u8, // offset=58
    pub endp_dest_idx: u8, // offset=59
    pub rt_tbl_idx: u8, // offset=60
    pub seq_num: u8, // offset=61
    pub frag_rule: u8, // offset=62
    pub frag_rule_idx: u8, // offset=63
    pub tbl_idx: bool, // offset=64
    _pad_1: [u8; 3],
    pub src_ip_addr: u32, // offset=68
    pub dest_ip_addr: u32, // offset=72
    pub protocol: u8, // offset=76
    _pad_2: [u8; 1],
    pub ip_id: u16, // offset=78
    pub tlated_ip_addr: u32, // offset=80
    pub ip_cksum_diff: u16, // offset=84
    pub hdr_ret: bool, // offset=86
    pub ll: bool, // offset=87
    pub tsp: bool, // offset=88
    pub ttl_dec: bool, // offset=89
    pub nat_exc_suppress: bool, // offset=90
    pub ingress_tc: u8, // offset=91
    pub egress_tc: u8, // offset=92
    pub pd: bool, // offset=93
    _pad_3: [u8; 2],
}
unsafe impl Sync for ipahal_pkt_status {}
const _: [(); 96] = [(); core::mem::size_of::<ipahal_pkt_status>()];
const _: [(); 8] = [(); core::mem::align_of::<ipahal_pkt_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_pkt_status, tag_info)];
const _: [(); 8] = [(); core::mem::offset_of!(ipahal_pkt_status, status_opcode)];
const _: [(); 12] = [(); core::mem::offset_of!(ipahal_pkt_status, exception)];
const _: [(); 16] = [(); core::mem::offset_of!(ipahal_pkt_status, status_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(ipahal_pkt_status, pkt_len)];
const _: [(); 24] = [(); core::mem::offset_of!(ipahal_pkt_status, metadata)];
const _: [(); 28] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_local)];
const _: [(); 29] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_hash)];
const _: [(); 30] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_global)];
const _: [(); 31] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_ret_hdr)];
const _: [(); 32] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_miss)];
const _: [(); 33] = [(); core::mem::offset_of!(ipahal_pkt_status, rt_local)];
const _: [(); 34] = [(); core::mem::offset_of!(ipahal_pkt_status, rt_hash)];
const _: [(); 35] = [(); core::mem::offset_of!(ipahal_pkt_status, ucp)];
const _: [(); 36] = [(); core::mem::offset_of!(ipahal_pkt_status, rt_miss)];
const _: [(); 37] = [(); core::mem::offset_of!(ipahal_pkt_status, nat_hit)];
const _: [(); 40] = [(); core::mem::offset_of!(ipahal_pkt_status, nat_type)];
const _: [(); 44] = [(); core::mem::offset_of!(ipahal_pkt_status, time_of_day_ctr)];
const _: [(); 48] = [(); core::mem::offset_of!(ipahal_pkt_status, hdr_local)];
const _: [(); 49] = [(); core::mem::offset_of!(ipahal_pkt_status, frag_hit)];
const _: [(); 50] = [(); core::mem::offset_of!(ipahal_pkt_status, flt_rule_id)];
const _: [(); 52] = [(); core::mem::offset_of!(ipahal_pkt_status, rt_rule_id)];
const _: [(); 54] = [(); core::mem::offset_of!(ipahal_pkt_status, nat_entry_idx)];
const _: [(); 56] = [(); core::mem::offset_of!(ipahal_pkt_status, hdr_offset)];
const _: [(); 58] = [(); core::mem::offset_of!(ipahal_pkt_status, endp_src_idx)];
const _: [(); 59] = [(); core::mem::offset_of!(ipahal_pkt_status, endp_dest_idx)];
const _: [(); 60] = [(); core::mem::offset_of!(ipahal_pkt_status, rt_tbl_idx)];
const _: [(); 61] = [(); core::mem::offset_of!(ipahal_pkt_status, seq_num)];
const _: [(); 62] = [(); core::mem::offset_of!(ipahal_pkt_status, frag_rule)];
const _: [(); 63] = [(); core::mem::offset_of!(ipahal_pkt_status, frag_rule_idx)];
const _: [(); 64] = [(); core::mem::offset_of!(ipahal_pkt_status, tbl_idx)];
const _: [(); 68] = [(); core::mem::offset_of!(ipahal_pkt_status, src_ip_addr)];
const _: [(); 72] = [(); core::mem::offset_of!(ipahal_pkt_status, dest_ip_addr)];
const _: [(); 76] = [(); core::mem::offset_of!(ipahal_pkt_status, protocol)];
const _: [(); 78] = [(); core::mem::offset_of!(ipahal_pkt_status, ip_id)];
const _: [(); 80] = [(); core::mem::offset_of!(ipahal_pkt_status, tlated_ip_addr)];
const _: [(); 84] = [(); core::mem::offset_of!(ipahal_pkt_status, ip_cksum_diff)];
const _: [(); 86] = [(); core::mem::offset_of!(ipahal_pkt_status, hdr_ret)];
const _: [(); 87] = [(); core::mem::offset_of!(ipahal_pkt_status, ll)];
const _: [(); 88] = [(); core::mem::offset_of!(ipahal_pkt_status, tsp)];
const _: [(); 89] = [(); core::mem::offset_of!(ipahal_pkt_status, ttl_dec)];
const _: [(); 90] = [(); core::mem::offset_of!(ipahal_pkt_status, nat_exc_suppress)];
const _: [(); 91] = [(); core::mem::offset_of!(ipahal_pkt_status, ingress_tc)];
const _: [(); 92] = [(); core::mem::offset_of!(ipahal_pkt_status, egress_tc)];
const _: [(); 93] = [(); core::mem::offset_of!(ipahal_pkt_status, pd)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_reg_ep_cfg_status {
    pub status_en: bool, // offset=0
    pub status_ep: u8, // offset=1
    pub status_location: bool, // offset=2
    pub status_pkt_suppress: u8, // offset=3
}
unsafe impl Sync for ipahal_reg_ep_cfg_status {}
const _: [(); 4] = [(); core::mem::size_of::<ipahal_reg_ep_cfg_status>()];
const _: [(); 1] = [(); core::mem::align_of::<ipahal_reg_ep_cfg_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_reg_ep_cfg_status, status_en)];
const _: [(); 1] = [(); core::mem::offset_of!(ipahal_reg_ep_cfg_status, status_ep)];
const _: [(); 2] = [(); core::mem::offset_of!(ipahal_reg_ep_cfg_status, status_location)];
const _: [(); 3] = [(); core::mem::offset_of!(ipahal_reg_ep_cfg_status, status_pkt_suppress)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_stats_init_drop {
    pub enabled_bitmask: [u32; 2], // offset=0
}
unsafe impl Sync for ipahal_stats_init_drop {}
const _: [(); 8] = [(); core::mem::size_of::<ipahal_stats_init_drop>()];
const _: [(); 4] = [(); core::mem::align_of::<ipahal_stats_init_drop>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_stats_init_drop, enabled_bitmask)];

// module-local | clang sizeof=128 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_stats_init_flt_rt {
    pub rule_id_bitmask: [u32; 32], // offset=0
}
unsafe impl Sync for ipahal_stats_init_flt_rt {}
const _: [(); 128] = [(); core::mem::size_of::<ipahal_stats_init_flt_rt>()];
const _: [(); 4] = [(); core::mem::align_of::<ipahal_stats_init_flt_rt>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_stats_init_flt_rt, rule_id_bitmask)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_stats_init_quota {
    pub enabled_bitmask: [u32; 2], // offset=0
}
unsafe impl Sync for ipahal_stats_init_quota {}
const _: [(); 8] = [(); core::mem::size_of::<ipahal_stats_init_quota>()];
const _: [(); 4] = [(); core::mem::align_of::<ipahal_stats_init_quota>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_stats_init_quota, enabled_bitmask)];

// module-local | clang sizeof=296 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipahal_stats_init_tethering {
    pub prod_bitmask: [u32; 2], // offset=0
    pub cons_bitmask: [[u32; 2]; 36], // offset=8
}
unsafe impl Sync for ipahal_stats_init_tethering {}
const _: [(); 296] = [(); core::mem::size_of::<ipahal_stats_init_tethering>()];
const _: [(); 4] = [(); core::mem::align_of::<ipahal_stats_init_tethering>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipahal_stats_init_tethering, prod_bitmask)];
const _: [(); 8] = [(); core::mem::offset_of!(ipahal_stats_init_tethering, cons_bitmask)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmem_cache { _opaque: [u8; 0] }
unsafe impl Sync for kmem_cache {}

// module-local | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lan_coal_stats {
    pub coal_rx: u64, // offset=0
    pub coal_left_as_is: u64, // offset=8
    pub coal_reconstructed: u64, // offset=16
    pub coal_pkts: u64, // offset=24
    pub coal_hdr_qmap_err: u64, // offset=32
    pub coal_hdr_nlo_err: u64, // offset=40
    pub coal_hdr_pkt_err: u64, // offset=48
    pub coal_csum_err: u64, // offset=56
    pub coal_ip_invalid: u64, // offset=64
    pub coal_trans_invalid: u64, // offset=72
    pub coal_veid: [u64; 17], // offset=80
    pub coal_tcp: u64, // offset=216
    pub coal_tcp_bytes: u64, // offset=224
    pub coal_udp: u64, // offset=232
    pub coal_udp_bytes: u64, // offset=240
}
unsafe impl Sync for lan_coal_stats {}
const _: [(); 248] = [(); core::mem::size_of::<lan_coal_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<lan_coal_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(lan_coal_stats, coal_rx)];
const _: [(); 8] = [(); core::mem::offset_of!(lan_coal_stats, coal_left_as_is)];
const _: [(); 16] = [(); core::mem::offset_of!(lan_coal_stats, coal_reconstructed)];
const _: [(); 24] = [(); core::mem::offset_of!(lan_coal_stats, coal_pkts)];
const _: [(); 32] = [(); core::mem::offset_of!(lan_coal_stats, coal_hdr_qmap_err)];
const _: [(); 40] = [(); core::mem::offset_of!(lan_coal_stats, coal_hdr_nlo_err)];
const _: [(); 48] = [(); core::mem::offset_of!(lan_coal_stats, coal_hdr_pkt_err)];
const _: [(); 56] = [(); core::mem::offset_of!(lan_coal_stats, coal_csum_err)];
const _: [(); 64] = [(); core::mem::offset_of!(lan_coal_stats, coal_ip_invalid)];
const _: [(); 72] = [(); core::mem::offset_of!(lan_coal_stats, coal_trans_invalid)];
const _: [(); 80] = [(); core::mem::offset_of!(lan_coal_stats, coal_veid)];
const _: [(); 216] = [(); core::mem::offset_of!(lan_coal_stats, coal_tcp)];
const _: [(); 224] = [(); core::mem::offset_of!(lan_coal_stats, coal_tcp_bytes)];
const _: [(); 232] = [(); core::mem::offset_of!(lan_coal_stats, coal_udp)];
const _: [(); 240] = [(); core::mem::offset_of!(lan_coal_stats, coal_udp_bytes)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mbox_chan { _opaque: [u8; 0] }
unsafe impl Sync for mbox_chan {}

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mbox_client {
    _pad_0: [u8; 56],
}
unsafe impl Sync for mbox_client {}
const _: [(); 56] = [(); core::mem::size_of::<mbox_client>()];
const _: [(); 8] = [(); core::mem::align_of::<mbox_client>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct napi_struct {
    _pad_0: [u8; 512],
}
unsafe impl Sync for napi_struct {}
const _: [(); 512] = [(); core::mem::size_of::<napi_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<napi_struct>()];

// kernel-abi | clang sizeof=2816 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct net_device {
    _pad_0: [u8; 2816],
}
unsafe impl Sync for net_device {}
const _: [(); 2816] = [(); core::mem::size_of::<net_device>()];
const _: [(); 64] = [(); core::mem::align_of::<net_device>()];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 896],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_smem_state { _opaque: [u8; 0] }
unsafe impl Sync for qcom_smem_state {}

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct raw_notifier_head {
    _pad_0: [u8; 8],
}
unsafe impl Sync for raw_notifier_head {}
const _: [(); 8] = [(); core::mem::size_of::<raw_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<raw_notifier_head>()];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 232],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct spinlock {
    _pad_0: [u8; 4],
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct tasklet_struct {
    _pad_0: [u8; 40],
}
unsafe impl Sync for tasklet_struct {}
const _: [(); 40] = [(); core::mem::size_of::<tasklet_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<tasklet_struct>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wakeup_source {
    _pad_0: [u8; 192],
}
unsafe impl Sync for wakeup_source {}
const _: [(); 192] = [(); core::mem::size_of::<wakeup_source>()];
const _: [(); 8] = [(); core::mem::align_of::<wakeup_source>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct work_struct {
    _pad_0: [u8; 32],
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

