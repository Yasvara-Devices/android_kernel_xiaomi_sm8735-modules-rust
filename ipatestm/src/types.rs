// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum fops_type
pub const IPA_TEST_REG_CHANNEL: u32 = 0 as u32;
pub const IPA_TEST_DATA_PATH_TEST_CHANNEL: u32 = 1 as u32;
pub const IPA_TEST_ULSO_DATA_PATH_TEST_CHANNEL: u32 = 2 as u32;
pub const MAX_FOPS: u32 = 3 as u32;

// enum gsi_chan_err
pub const GSI_CHAN_INVALID_TRE_ERR: u32 = 0 as u32;
pub const GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR: u32 = 1 as u32;
pub const GSI_CHAN_OUT_OF_BUFFERS_ERR: u32 = 2 as u32;
pub const GSI_CHAN_OUT_OF_RESOURCES_ERR: u32 = 3 as u32;
pub const GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR: u32 = 4 as u32;
pub const GSI_CHAN_HWO_1_ERR: u32 = 5 as u32;

// enum gsi_chan_mode
pub const GSI_CHAN_MODE_CALLBACK: u32 = 0 as u32;
pub const GSI_CHAN_MODE_POLL: u32 = 1 as u32;

// enum gsi_chan_prot
pub const GSI_CHAN_PROT_MHI: u32 = 0 as u32;
pub const GSI_CHAN_PROT_XHCI: u32 = 1 as u32;
pub const GSI_CHAN_PROT_GPI: u32 = 2 as u32;
pub const GSI_CHAN_PROT_XDCI: u32 = 3 as u32;
pub const GSI_CHAN_PROT_WDI2: u32 = 4 as u32;
pub const GSI_CHAN_PROT_GCI: u32 = 5 as u32;
pub const GSI_CHAN_PROT_WDI3: u32 = 6 as u32;
pub const GSI_CHAN_PROT_MHIP: u32 = 7 as u32;
pub const GSI_CHAN_PROT_AQC: u32 = 8 as u32;
pub const GSI_CHAN_PROT_11AD: u32 = 9 as u32;
pub const GSI_CHAN_PROT_MHIC: u32 = 10 as u32;
pub const GSI_CHAN_PROT_QDSS: u32 = 11 as u32;
pub const GSI_CHAN_PROT_RTK: u32 = 12 as u32;
pub const GSI_CHAN_PROT_NTN: u32 = 13 as u32;
pub const GSI_CHAN_PROT_WDI3_V2: u32 = 15 as u32;

// enum gsi_chan_ring_elem_size
pub const GSI_CHAN_RE_SIZE_4B: u32 = 4 as u32;
pub const GSI_CHAN_RE_SIZE_8B: u32 = 8 as u32;
pub const GSI_CHAN_RE_SIZE_16B: u32 = 16 as u32;
pub const GSI_CHAN_RE_SIZE_32B: u32 = 32 as u32;
pub const GSI_CHAN_RE_SIZE_64B: u32 = 64 as u32;

// enum gsi_chan_use_db_eng
pub const GSI_CHAN_DIRECT_MODE: u32 = 0 as u32;
pub const GSI_CHAN_DB_MODE: u32 = 1 as u32;

// enum gsi_evt_chtype
pub const GSI_EVT_CHTYPE_MHI_EV: u32 = 0 as u32;
pub const GSI_EVT_CHTYPE_XHCI_EV: u32 = 1 as u32;
pub const GSI_EVT_CHTYPE_GPI_EV: u32 = 2 as u32;
pub const GSI_EVT_CHTYPE_XDCI_EV: u32 = 3 as u32;
pub const GSI_EVT_CHTYPE_WDI2_EV: u32 = 4 as u32;
pub const GSI_EVT_CHTYPE_GCI_EV: u32 = 5 as u32;
pub const GSI_EVT_CHTYPE_WDI3_EV: u32 = 6 as u32;
pub const GSI_EVT_CHTYPE_MHIP_EV: u32 = 7 as u32;
pub const GSI_EVT_CHTYPE_AQC_EV: u32 = 8 as u32;
pub const GSI_EVT_CHTYPE_11AD_EV: u32 = 9 as u32;
pub const GSI_EVT_CHTYPE_RTK_EV: u32 = 12 as u32;
pub const GSI_EVT_CHTYPE_NTN_EV: u32 = 13 as u32;
pub const GSI_EVT_CHTYPE_WDI3_V2_EV: u32 = 15 as u32;

// enum gsi_evt_err
pub const GSI_EVT_OUT_OF_BUFFERS_ERR: u32 = 0 as u32;
pub const GSI_EVT_OUT_OF_RESOURCES_ERR: u32 = 1 as u32;
pub const GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR: u32 = 2 as u32;
pub const GSI_EVT_EVT_RING_EMPTY_ERR: u32 = 3 as u32;

// enum gsi_evt_ring_elem_size
pub const GSI_EVT_RING_RE_SIZE_4B: u32 = 4 as u32;
pub const GSI_EVT_RING_RE_SIZE_8B: u32 = 8 as u32;
pub const GSI_EVT_RING_RE_SIZE_16B: u32 = 16 as u32;
pub const GSI_EVT_RING_RE_SIZE_32B: u32 = 32 as u32;

// enum gsi_intr_type
pub const GSI_INTR_MSI: u32 = 0 as u32;
pub const GSI_INTR_IRQ: u32 = 1 as u32;

// enum gsi_max_prefetch
pub const GSI_ONE_PREFETCH_SEG: u32 = 0 as u32;
pub const GSI_TWO_PREFETCH_SEG: u32 = 1 as u32;

// enum gsi_xfer_elem_type
pub const GSI_XFER_ELEM_DATA: u32 = 0 as u32;
pub const GSI_XFER_ELEM_IMME_CMD: u32 = 1 as u32;
pub const GSI_XFER_ELEM_NOP: u32 = 2 as u32;

// enum hdr_total_len_or_pad_type
pub const IPA_HDR_PAD: u32 = 0 as u32;
pub const IPA_HDR_TOTAL_LEN: u32 = 1 as u32;

// enum ipa_aggr_en_type
pub const IPA_BYPASS_AGGR: u32 = 0 as u32;
pub const IPA_ENABLE_AGGR: u32 = 1 as u32;
pub const IPA_ENABLE_DEAGGR: u32 = 2 as u32;

// enum ipa_aggr_mode
pub const IPA_MBIM_AGGR: u32 = 0 as u32;
pub const IPA_QCNCM_AGGR: u32 = 1 as u32;

// enum ipa_aggr_type
pub const IPA_MBIM_16: u32 = 0 as u32;
pub const IPA_HDLC: u32 = 1 as u32;
pub const IPA_TLP: u32 = 2 as u32;
pub const IPA_RNDIS: u32 = 3 as u32;
pub const IPA_GENERIC: u32 = 4 as u32;
pub const IPA_COALESCE: u32 = 5 as u32;
pub const IPA_QCMAP: u32 = 6 as u32;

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

// enum ipa_irq_type
pub const IPA_BAD_SNOC_ACCESS_IRQ: u32 = 0 as u32;
pub const IPA_UC_IRQ_0: u32 = 1 as u32;
pub const IPA_UC_IRQ_1: u32 = 2 as u32;
pub const IPA_UC_IRQ_2: u32 = 3 as u32;
pub const IPA_UC_IRQ_3: u32 = 4 as u32;
pub const IPA_UC_IN_Q_NOT_EMPTY_IRQ: u32 = 5 as u32;
pub const IPA_UC_RX_CMD_Q_NOT_FULL_IRQ: u32 = 6 as u32;
pub const IPA_PROC_TO_UC_ACK_Q_NOT_EMPTY_IRQ: u32 = 7 as u32;
pub const IPA_RX_ERR_IRQ: u32 = 8 as u32;
pub const IPA_DEAGGR_ERR_IRQ: u32 = 9 as u32;
pub const IPA_TX_ERR_IRQ: u32 = 10 as u32;
pub const IPA_STEP_MODE_IRQ: u32 = 11 as u32;
pub const IPA_PROC_ERR_IRQ: u32 = 12 as u32;
pub const IPA_TX_SUSPEND_IRQ: u32 = 13 as u32;
pub const IPA_TX_HOLB_DROP_IRQ: u32 = 14 as u32;
pub const IPA_BAM_GSI_IDLE_IRQ: u32 = 15 as u32;
pub const IPA_PIPE_YELLOW_MARKER_BELOW_IRQ: u32 = 16 as u32;
pub const IPA_PIPE_RED_MARKER_BELOW_IRQ: u32 = 17 as u32;
pub const IPA_PIPE_YELLOW_MARKER_ABOVE_IRQ: u32 = 18 as u32;
pub const IPA_PIPE_RED_MARKER_ABOVE_IRQ: u32 = 19 as u32;
pub const IPA_UCP_IRQ: u32 = 20 as u32;
pub const IPA_DCMP_IRQ: u32 = 21 as u32;
pub const IPA_GSI_EE_IRQ: u32 = 22 as u32;
pub const IPA_GSI_IPA_IF_TLV_RCVD_IRQ: u32 = 23 as u32;
pub const IPA_GSI_UC_IRQ: u32 = 24 as u32;
pub const IPA_TLV_LEN_MIN_DSM_IRQ: u32 = 25 as u32;
pub const IPA_DRBIP_PKT_EXCEED_MAX_SIZE_IRQ: u32 = 26 as u32;
pub const IPA_DRBIP_DATA_SCTR_CFG_ERROR_IRQ: u32 = 27 as u32;
pub const IPA_DRBIP_IMM_CMD_NO_FLSH_HZRD_IRQ: u32 = 28 as u32;
pub const IPA_IRQ_MAX: u32 = 29 as u32;

// enum ipa_mode_type
pub const IPA_BASIC: u32 = 0 as u32;
pub const IPA_ENABLE_FRAMING_HDLC: u32 = 1 as u32;
pub const IPA_ENABLE_DEFRAMING_HDLC: u32 = 2 as u32;
pub const IPA_DMA: u32 = 3 as u32;

// enum ipa_rm_event
pub const IPA_RM_RESOURCE_GRANTED: u32 = 0 as u32;
pub const IPA_RM_RESOURCE_RELEASED: u32 = 1 as u32;

// enum ipa_rm_resource_name
pub const IPA_RM_RESOURCE_Q6_PROD: u32 = 0 as u32;
pub const IPA_RM_RESOURCE_Q6_CONS: u32 = 1 as u32;
pub const IPA_RM_RESOURCE_USB_PROD: u32 = 2 as u32;
pub const IPA_RM_RESOURCE_USB_CONS: u32 = 3 as u32;
pub const IPA_RM_RESOURCE_USB_DPL_DUMMY_PROD: u32 = 4 as u32;
pub const IPA_RM_RESOURCE_USB_DPL_CONS: u32 = 5 as u32;
pub const IPA_RM_RESOURCE_HSIC_PROD: u32 = 6 as u32;
pub const IPA_RM_RESOURCE_HSIC_CONS: u32 = 7 as u32;
pub const IPA_RM_RESOURCE_STD_ECM_PROD: u32 = 8 as u32;
pub const IPA_RM_RESOURCE_APPS_CONS: u32 = 9 as u32;
pub const IPA_RM_RESOURCE_RNDIS_PROD: u32 = 10 as u32;
pub const IPA_RM_RESOURCE_WWAN_0_PROD: u32 = 12 as u32;
pub const IPA_RM_RESOURCE_WLAN_PROD: u32 = 14 as u32;
pub const IPA_RM_RESOURCE_WLAN_CONS: u32 = 15 as u32;
pub const IPA_RM_RESOURCE_ODU_ADAPT_PROD: u32 = 16 as u32;
pub const IPA_RM_RESOURCE_ODU_ADAPT_CONS: u32 = 17 as u32;
pub const IPA_RM_RESOURCE_MHI_PROD: u32 = 18 as u32;
pub const IPA_RM_RESOURCE_MHI_CONS: u32 = 19 as u32;
pub const IPA_RM_RESOURCE_ETHERNET_PROD: u32 = 20 as u32;
pub const IPA_RM_RESOURCE_ETHERNET_CONS: u32 = 21 as u32;

// enum ipa_usb_gsi_chan_dir
pub const CHAN_DIR_FROM_GSI: u32 = 0 as u32;
pub const CHAN_DIR_TO_GSI: u32 = 1 as u32;

// enum ut_wq_cmd
pub const UT_WQ_REQ: u32 = 0 as u32;
pub const UT_WQ_REL: u32 = 1 as u32;

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aea276ca2d38 {
    pub add_dependency: Option<unsafe extern "C" fn(u32, u32) -> i32>, // offset=0
    pub resource_request: Option<unsafe extern "C" fn(u32) -> i32>, // offset=8
    pub resource_release: Option<unsafe extern "C" fn(u32) -> i32>, // offset=16
    pub consumer_cb: Option<unsafe extern "C" fn(u32, u32) -> i32>, // offset=24
    pub wq: *mut workqueue_struct, // offset=32
}
unsafe impl Sync for __anon_rec_aea276ca2d38 {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_aea276ca2d38>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_aea276ca2d38>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_aea276ca2d38, add_dependency)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_aea276ca2d38, resource_request)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_aea276ca2d38, resource_release)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_aea276ca2d38, consumer_cb)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_aea276ca2d38, wq)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_feec10d386c3 {
    _pad_0: [u8; 8],
    pub csum: u32, // offset=8
    _pad_1: [u8; 44],
}
unsafe impl Sync for __anon_rec_feec10d386c3 {}
const _: [(); 56] = [(); core::mem::size_of::<__anon_rec_feec10d386c3>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_feec10d386c3>()];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_feec10d386c3, csum)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __kfifo {
    pub r#in: u32, // offset=0
    pub out: u32, // offset=4
    _pad_0: [u8; 16],
}
unsafe impl Sync for __kfifo {}
const _: [(); 24] = [(); core::mem::size_of::<__kfifo>()];
const _: [(); 8] = [(); core::mem::align_of::<__kfifo>()];
const _: [(); 0] = [(); core::mem::offset_of!(__kfifo, r#in)];
const _: [(); 4] = [(); core::mem::offset_of!(__kfifo, out)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    _pad_1: [u8; 32],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];

// module-local | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct channel_dev {
    pub class: *mut class, // offset=0
    pub dev_num: u32, // offset=8
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=16
    pub cdev: cdev, // offset=24
    pub ep: test_endpoint_sys, // offset=128
    pub dma_ep: ipa_dma_chan, // offset=432
    pub mem: ipa_mem_buffer, // offset=440
    pub mem_buff_index: i32, // offset=464
    _pad_1: [u8; 4],
    pub test: *mut test_context, // offset=472
    pub index: i32, // offset=480
    pub name: [u8; 20], // offset=484
    pub rx_pool_inited: i32, // offset=504
    pub ipa_client_hdl: i32, // offset=508
}
unsafe impl Sync for channel_dev {}
const _: [(); 512] = [(); core::mem::size_of::<channel_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<channel_dev>()];
const _: [(); 0] = [(); core::mem::offset_of!(channel_dev, class)];
const _: [(); 8] = [(); core::mem::offset_of!(channel_dev, dev_num)];
const _: [(); 16] = [(); core::mem::offset_of!(channel_dev, dev)];
const _: [(); 24] = [(); core::mem::offset_of!(channel_dev, cdev)];
const _: [(); 128] = [(); core::mem::offset_of!(channel_dev, ep)];
const _: [(); 432] = [(); core::mem::offset_of!(channel_dev, dma_ep)];
const _: [(); 440] = [(); core::mem::offset_of!(channel_dev, mem)];
const _: [(); 464] = [(); core::mem::offset_of!(channel_dev, mem_buff_index)];
const _: [(); 472] = [(); core::mem::offset_of!(channel_dev, test)];
const _: [(); 480] = [(); core::mem::offset_of!(channel_dev, index)];
const _: [(); 484] = [(); core::mem::offset_of!(channel_dev, name)];
const _: [(); 504] = [(); core::mem::offset_of!(channel_dev, rx_pool_inited)];
const _: [(); 508] = [(); core::mem::offset_of!(channel_dev, ipa_client_hdl)];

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

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct datapath_ctx {
    pub lock: mutex, // offset=0
    pub fifo: kfifo_rec_ptr_2, // offset=24
    pub write_done_completion: completion, // offset=48
    pub ipa_receive_completion: completion, // offset=80
}
unsafe impl Sync for datapath_ctx {}
const _: [(); 112] = [(); core::mem::size_of::<datapath_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<datapath_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(datapath_ctx, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(datapath_ctx, fifo)];
const _: [(); 48] = [(); core::mem::offset_of!(datapath_ctx, write_done_completion)];
const _: [(); 80] = [(); core::mem::offset_of!(datapath_ctx, ipa_receive_completion)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 824],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_manager_type {
    pub user_data: *mut core::ffi::c_void, // offset=0
    pub notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, // offset=8
    pub release_function: Option<unsafe extern "C" fn() -> i32>, // offset=16
    pub request_function: Option<unsafe extern "C" fn() -> i32>, // offset=24
}
unsafe impl Sync for device_manager_type {}
const _: [(); 32] = [(); core::mem::size_of::<device_manager_type>()];
const _: [(); 8] = [(); core::mem::align_of::<device_manager_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_manager_type, user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(device_manager_type, notify_cb)];
const _: [(); 16] = [(); core::mem::offset_of!(device_manager_type, release_function)];
const _: [(); 24] = [(); core::mem::offset_of!(device_manager_type, request_function)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct exception_hdl_data {
    pub class: *mut class, // offset=0
    pub dev: *mut device, // offset=8
    pub p_cdev: *mut cdev, // offset=16
    pub dev_num: u32, // offset=24
    _pad_0: [u8; 4],
    pub notify_cb_data: notify_cb_data_st, // offset=32
}
unsafe impl Sync for exception_hdl_data {}
const _: [(); 56] = [(); core::mem::size_of::<exception_hdl_data>()];
const _: [(); 8] = [(); core::mem::align_of::<exception_hdl_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(exception_hdl_data, class)];
const _: [(); 8] = [(); core::mem::offset_of!(exception_hdl_data, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(exception_hdl_data, p_cdev)];
const _: [(); 24] = [(); core::mem::offset_of!(exception_hdl_data, dev_num)];
const _: [(); 32] = [(); core::mem::offset_of!(exception_hdl_data, notify_cb_data)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 40],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    _pad_2: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_3: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_4: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gsi_chan_err_notify {
    _pad_0: [u8; 8],
    pub evt_id: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for gsi_chan_err_notify {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_chan_err_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_err_notify>()];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_err_notify, evt_id)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_props {
    pub prot: u32, // offset=0
    pub dir: u32, // offset=4
    pub ch_id: u8, // offset=8
    _pad_0: [u8; 7],
    pub evt_ring_hdl: u64, // offset=16
    pub re_size: u32, // offset=24
    pub ring_len: u32, // offset=28
    _pad_1: [u8; 8],
    pub ring_base_addr: u64, // offset=40
    pub db_in_bytes: u8, // offset=48
    _pad_2: [u8; 7],
    pub ring_base_vaddr: *mut core::ffi::c_void, // offset=56
    pub use_db_eng: u32, // offset=64
    pub max_prefetch: u32, // offset=68
    pub low_weight: u8, // offset=72
    _pad_3: [u8; 15],
    pub xfer_cb: Option<unsafe extern "C" fn(*mut gsi_chan_xfer_notify)>, // offset=88
    pub err_cb: Option<unsafe extern "C" fn(*mut gsi_chan_err_notify)>, // offset=96
    _pad_4: [u8; 8],
    pub chan_user_data: *mut core::ffi::c_void, // offset=112
}
unsafe impl Sync for gsi_chan_props {}
const _: [(); 120] = [(); core::mem::size_of::<gsi_chan_props>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_props, prot)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_chan_props, dir)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_props, ch_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_props, evt_ring_hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_chan_props, re_size)];
const _: [(); 28] = [(); core::mem::offset_of!(gsi_chan_props, ring_len)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_chan_props, ring_base_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_chan_props, db_in_bytes)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_chan_props, ring_base_vaddr)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_chan_props, use_db_eng)];
const _: [(); 68] = [(); core::mem::offset_of!(gsi_chan_props, max_prefetch)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_chan_props, low_weight)];
const _: [(); 88] = [(); core::mem::offset_of!(gsi_chan_props, xfer_cb)];
const _: [(); 96] = [(); core::mem::offset_of!(gsi_chan_props, err_cb)];
const _: [(); 112] = [(); core::mem::offset_of!(gsi_chan_props, chan_user_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_xfer_notify {
    _pad_0: [u8; 8],
    pub xfer_user_data: *mut core::ffi::c_void, // offset=8
    _pad_1: [u8; 4],
    pub bytes_xfered: u16, // offset=20
    _pad_2: [u8; 2],
}
unsafe impl Sync for gsi_chan_xfer_notify {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_chan_xfer_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_xfer_notify>()];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, xfer_user_data)];
const _: [(); 20] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, bytes_xfered)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct gsi_evt_err_notify {
    _pad_0: [u8; 8],
    pub evt_id: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for gsi_evt_err_notify {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_evt_err_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_err_notify>()];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_evt_err_notify, evt_id)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_evt_ring_props {
    pub intf: u32, // offset=0
    pub intr: u32, // offset=4
    pub re_size: u32, // offset=8
    pub ring_len: u32, // offset=12
    pub ring_base_addr: u64, // offset=16
    pub ring_base_vaddr: *mut core::ffi::c_void, // offset=24
    pub int_modt: u16, // offset=32
    pub int_modc: u8, // offset=34
    _pad_0: [u8; 37],
    pub rp_update_addr: u64, // offset=72
    _pad_1: [u8; 8],
    pub exclusive: bool, // offset=88
    _pad_2: [u8; 7],
    pub err_cb: Option<unsafe extern "C" fn(*mut gsi_evt_err_notify)>, // offset=96
    pub user_data: *mut core::ffi::c_void, // offset=104
    _pad_3: [u8; 16],
}
unsafe impl Sync for gsi_evt_ring_props {}
const _: [(); 128] = [(); core::mem::size_of::<gsi_evt_ring_props>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_ring_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_evt_ring_props, intf)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_evt_ring_props, intr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_evt_ring_props, re_size)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_len)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_base_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_base_vaddr)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_evt_ring_props, int_modt)];
const _: [(); 34] = [(); core::mem::offset_of!(gsi_evt_ring_props, int_modc)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_evt_ring_props, rp_update_addr)];
const _: [(); 88] = [(); core::mem::offset_of!(gsi_evt_ring_props, exclusive)];
const _: [(); 96] = [(); core::mem::offset_of!(gsi_evt_ring_props, err_cb)];
const _: [(); 104] = [(); core::mem::offset_of!(gsi_evt_ring_props, user_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_xfer_elem {
    pub addr: u64, // offset=0
    pub len: u16, // offset=8
    pub flags: u16, // offset=10
    pub r#type: u32, // offset=12
    pub xfer_user_data: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for gsi_xfer_elem {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_xfer_elem>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_xfer_elem>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_xfer_elem, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_xfer_elem, len)];
const _: [(); 10] = [(); core::mem::offset_of!(gsi_xfer_elem, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_xfer_elem, r#type)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_xfer_elem, xfer_user_data)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 528],
    pub i_cdev: *mut cdev, // offset=528
    _pad_1: [u8; 24],
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 528] = [(); core::mem::offset_of!(inode, i_cdev)];

// kernel-abi | clang sizeof=49448 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_context {
    _pad_0: [u8; 33888],
    pub ctrl: *mut ipa3_controller, // offset=33888
    _pad_1: [u8; 15552],
}
unsafe impl Sync for ipa3_context {}
const _: [(); 49448] = [(); core::mem::size_of::<ipa3_context>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_context>()];
const _: [(); 33888] = [(); core::mem::offset_of!(ipa3_context, ctrl)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa3_controller {
    pub mem_partition: *mut ipa3_mem_partition, // offset=0
    _pad_0: [u8; 176],
}
unsafe impl Sync for ipa3_controller {}
const _: [(); 184] = [(); core::mem::size_of::<ipa3_controller>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa3_controller>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa3_controller, mem_partition)];

// kernel-abi | clang sizeof=376 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ipa3_mem_partition {
    _pad_0: [u8; 376],
}
unsafe impl Sync for ipa3_mem_partition {}
const _: [(); 376] = [(); core::mem::size_of::<ipa3_mem_partition>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa3_mem_partition>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_channel_config {
    pub head_marker: u8, // offset=0
    _pad_0: [u8; 3],
    pub client: u32, // offset=4
    pub index: i32, // offset=8
    _pad_1: [u8; 4],
    pub config_size: u64, // offset=16
    pub cfg: *mut core::ffi::c_void, // offset=24
    pub en_status: bool, // offset=32
    pub tail_marker: u8, // offset=33
    _pad_2: [u8; 6],
}
unsafe impl Sync for ipa_channel_config {}
const _: [(); 40] = [(); core::mem::size_of::<ipa_channel_config>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_channel_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_channel_config, head_marker)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_channel_config, client)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_channel_config, index)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_channel_config, config_size)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_channel_config, cfg)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_channel_config, en_status)];
const _: [(); 33] = [(); core::mem::offset_of!(ipa_channel_config, tail_marker)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_dma_chan {
    pub dest_pipe_index: u32, // offset=0
    pub src_pipe_index: u32, // offset=4
}
unsafe impl Sync for ipa_dma_chan {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_dma_chan>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_dma_chan>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_dma_chan, dest_pipe_index)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_dma_chan, src_pipe_index)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg {
    _pad_0: [u8; 12],
    pub hdr: ipa_ep_cfg_hdr, // offset=12
    pub hdr_ext: ipa_ep_cfg_hdr_ext, // offset=48
    pub mode: ipa_ep_cfg_mode, // offset=88
    pub aggr: ipa_ep_cfg_aggr, // offset=96
    pub deaggr: ipa_ep_cfg_deaggr, // offset=124
    pub route: ipa_ep_cfg_route, // offset=144
    _pad_1: [u8; 44],
}
unsafe impl Sync for ipa_ep_cfg {}
const _: [(); 192] = [(); core::mem::size_of::<ipa_ep_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_ep_cfg>()];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_ep_cfg, hdr)];
const _: [(); 48] = [(); core::mem::offset_of!(ipa_ep_cfg, hdr_ext)];
const _: [(); 88] = [(); core::mem::offset_of!(ipa_ep_cfg, mode)];
const _: [(); 96] = [(); core::mem::offset_of!(ipa_ep_cfg, aggr)];
const _: [(); 124] = [(); core::mem::offset_of!(ipa_ep_cfg, deaggr)];
const _: [(); 144] = [(); core::mem::offset_of!(ipa_ep_cfg, route)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_aggr {
    pub aggr_en: u32, // offset=0
    pub aggr: u32, // offset=4
    pub aggr_byte_limit: u32, // offset=8
    pub aggr_time_limit: u32, // offset=12
    _pad_0: [u8; 12],
}
unsafe impl Sync for ipa_ep_cfg_aggr {}
const _: [(); 28] = [(); core::mem::size_of::<ipa_ep_cfg_aggr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_aggr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_aggr, aggr_en)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ep_cfg_aggr, aggr)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_ep_cfg_aggr, aggr_byte_limit)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_ep_cfg_aggr, aggr_time_limit)];

// kernel-abi | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_ctrl {
    pub ipa_ep_suspend: bool, // offset=0
    pub ipa_ep_delay: bool, // offset=1
}
unsafe impl Sync for ipa_ep_cfg_ctrl {}
const _: [(); 2] = [(); core::mem::size_of::<ipa_ep_cfg_ctrl>()];
const _: [(); 1] = [(); core::mem::align_of::<ipa_ep_cfg_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_ctrl, ipa_ep_suspend)];
const _: [(); 1] = [(); core::mem::offset_of!(ipa_ep_cfg_ctrl, ipa_ep_delay)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_deaggr {
    pub deaggr_hdr_len: u32, // offset=0
    _pad_0: [u8; 1],
    pub packet_offset_valid: bool, // offset=5
    _pad_1: [u8; 2],
    pub packet_offset_location: u32, // offset=8
    _pad_2: [u8; 8],
}
unsafe impl Sync for ipa_ep_cfg_deaggr {}
const _: [(); 20] = [(); core::mem::size_of::<ipa_ep_cfg_deaggr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_deaggr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_deaggr, deaggr_hdr_len)];
const _: [(); 5] = [(); core::mem::offset_of!(ipa_ep_cfg_deaggr, packet_offset_valid)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_ep_cfg_deaggr, packet_offset_location)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_hdr {
    pub hdr_len: u32, // offset=0
    _pad_0: [u8; 8],
    pub hdr_additional_const_len: u32, // offset=12
    pub hdr_ofst_pkt_size_valid: u32, // offset=16
    pub hdr_ofst_pkt_size: u32, // offset=20
    _pad_1: [u8; 4],
    pub hdr_remove_additional: u32, // offset=28
    _pad_2: [u8; 4],
}
unsafe impl Sync for ipa_ep_cfg_hdr {}
const _: [(); 36] = [(); core::mem::size_of::<ipa_ep_cfg_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr, hdr_len)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr, hdr_additional_const_len)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr, hdr_ofst_pkt_size_valid)];
const _: [(); 20] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr, hdr_ofst_pkt_size)];
const _: [(); 28] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr, hdr_remove_additional)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_hdr_ext {
    _pad_0: [u8; 4],
    pub hdr_total_len_or_pad_offset: u32, // offset=4
    pub hdr_payload_len_inc_padding: bool, // offset=8
    _pad_1: [u8; 3],
    pub hdr_total_len_or_pad: u32, // offset=12
    pub hdr_total_len_or_pad_valid: bool, // offset=16
    pub hdr_little_endian: bool, // offset=17
    _pad_2: [u8; 22],
}
unsafe impl Sync for ipa_ep_cfg_hdr_ext {}
const _: [(); 40] = [(); core::mem::size_of::<ipa_ep_cfg_hdr_ext>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_ep_cfg_hdr_ext>()];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr_ext, hdr_total_len_or_pad_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr_ext, hdr_payload_len_inc_padding)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr_ext, hdr_total_len_or_pad)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr_ext, hdr_total_len_or_pad_valid)];
const _: [(); 17] = [(); core::mem::offset_of!(ipa_ep_cfg_hdr_ext, hdr_little_endian)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_holb {
    pub tmr_val: u32, // offset=0
    _pad_0: [u8; 8],
    pub en: u16, // offset=12
    _pad_1: [u8; 2],
}
unsafe impl Sync for ipa_ep_cfg_holb {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_ep_cfg_holb>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_holb>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_holb, tmr_val)];
const _: [(); 12] = [(); core::mem::offset_of!(ipa_ep_cfg_holb, en)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_mode {
    pub mode: u32, // offset=0
    pub dst: u32, // offset=4
}
unsafe impl Sync for ipa_ep_cfg_mode {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_ep_cfg_mode>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_mode>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_mode, mode)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ep_cfg_mode, dst)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ep_cfg_route {
    pub rt_tbl_hdl: u32, // offset=0
}
unsafe impl Sync for ipa_ep_cfg_route {}
const _: [(); 4] = [(); core::mem::size_of::<ipa_ep_cfg_route>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ep_cfg_route>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ep_cfg_route, rt_tbl_hdl)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_gsi_ep_config {
    _pad_0: [u8; 4],
    pub ipa_gsi_chan_num: i32, // offset=4
    _pad_1: [u8; 20],
}
unsafe impl Sync for ipa_gsi_ep_config {}
const _: [(); 28] = [(); core::mem::size_of::<ipa_gsi_ep_config>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_gsi_ep_config>()];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_gsi_ep_config, ipa_gsi_chan_num)];

// kernel-abi | clang sizeof=308 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_hdr_add {
    pub name: [u8; 32], // offset=0
    pub hdr: [u8; 255], // offset=32
    pub hdr_len: u8, // offset=287
    _pad_0: [u8; 4],
    pub is_partial: u8, // offset=292
    _pad_1: [u8; 3],
    pub hdr_hdl: u32, // offset=296
    pub status: i32, // offset=300
    _pad_2: [u8; 4],
}
unsafe impl Sync for ipa_hdr_add {}
const _: [(); 308] = [(); core::mem::size_of::<ipa_hdr_add>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_hdr_add>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_hdr_add, name)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_hdr_add, hdr)];
const _: [(); 287] = [(); core::mem::offset_of!(ipa_hdr_add, hdr_len)];
const _: [(); 292] = [(); core::mem::offset_of!(ipa_hdr_add, is_partial)];
const _: [(); 296] = [(); core::mem::offset_of!(ipa_hdr_add, hdr_hdl)];
const _: [(); 300] = [(); core::mem::offset_of!(ipa_hdr_add, status)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ioc_add_hdr {
    pub commit: u8, // offset=0
    pub num_hdrs: u8, // offset=1
    _pad_0: [u8; 2],
    pub hdr: [ipa_hdr_add; 0], // offset=4
}
unsafe impl Sync for ipa_ioc_add_hdr {}
const _: [(); 4] = [(); core::mem::size_of::<ipa_ioc_add_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_add_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ioc_add_hdr, commit)];
const _: [(); 1] = [(); core::mem::offset_of!(ipa_ioc_add_hdr, num_hdrs)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ioc_add_hdr, hdr)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ioc_add_rt_rule {
    pub commit: u8, // offset=0
    _pad_0: [u8; 3],
    pub ip: u32, // offset=4
    pub rt_tbl_name: [u8; 32], // offset=8
    pub num_rules: u8, // offset=40
    _pad_1: [u8; 3],
    pub rules: [ipa_rt_rule_add; 0], // offset=44
}
unsafe impl Sync for ipa_ioc_add_rt_rule {}
const _: [(); 44] = [(); core::mem::size_of::<ipa_ioc_add_rt_rule>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_add_rt_rule>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ioc_add_rt_rule, commit)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ioc_add_rt_rule, ip)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_ioc_add_rt_rule, rt_tbl_name)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa_ioc_add_rt_rule, num_rules)];
const _: [(); 44] = [(); core::mem::offset_of!(ipa_ioc_add_rt_rule, rules)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ioc_get_rt_tbl {
    pub ip: u32, // offset=0
    pub name: [u8; 32], // offset=4
    pub hdl: u32, // offset=36
}
unsafe impl Sync for ipa_ioc_get_rt_tbl {}
const _: [(); 40] = [(); core::mem::size_of::<ipa_ioc_get_rt_tbl>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_get_rt_tbl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ioc_get_rt_tbl, ip)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_ioc_get_rt_tbl, name)];
const _: [(); 36] = [(); core::mem::offset_of!(ipa_ioc_get_rt_tbl, hdl)];

// kernel-abi | clang sizeof=164 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ioc_rx_intf_prop {
    pub ip: u32, // offset=0
    _pad_0: [u8; 152],
    pub src_pipe: u32, // offset=156
    _pad_1: [u8; 4],
}
unsafe impl Sync for ipa_ioc_rx_intf_prop {}
const _: [(); 164] = [(); core::mem::size_of::<ipa_ioc_rx_intf_prop>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_rx_intf_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ioc_rx_intf_prop, ip)];
const _: [(); 156] = [(); core::mem::offset_of!(ipa_ioc_rx_intf_prop, src_pipe)];

// kernel-abi | clang sizeof=200 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_ioc_tx_intf_prop {
    pub ip: u32, // offset=0
    _pad_0: [u8; 152],
    pub dst_pipe: u32, // offset=156
    _pad_1: [u8; 4],
    pub hdr_name: [u8; 32], // offset=164
    _pad_2: [u8; 4],
}
unsafe impl Sync for ipa_ioc_tx_intf_prop {}
const _: [(); 200] = [(); core::mem::size_of::<ipa_ioc_tx_intf_prop>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_ioc_tx_intf_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_ioc_tx_intf_prop, ip)];
const _: [(); 156] = [(); core::mem::offset_of!(ipa_ioc_tx_intf_prop, dst_pipe)];
const _: [(); 164] = [(); core::mem::offset_of!(ipa_ioc_tx_intf_prop, hdr_name)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_mem_buffer {
    pub base: *mut core::ffi::c_void, // offset=0
    pub phys_base: u64, // offset=8
    pub size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa_mem_buffer {}
const _: [(); 24] = [(); core::mem::size_of::<ipa_mem_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_mem_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_mem_buffer, base)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_mem_buffer, phys_base)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_mem_buffer, size)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct ipa_pkt_init_ex_hdr_ofst_set {
    _pad_0: [u8; 36],
}
unsafe impl Sync for ipa_pkt_init_ex_hdr_ofst_set {}
const _: [(); 36] = [(); core::mem::size_of::<ipa_pkt_init_ex_hdr_ofst_set>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_pkt_init_ex_hdr_ofst_set>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rm_create_params {
    pub name: u32, // offset=0
    _pad_0: [u8; 4],
    pub reg_params: ipa_rm_register_params, // offset=8
    pub request_resource: Option<unsafe extern "C" fn() -> i32>, // offset=24
    pub release_resource: Option<unsafe extern "C" fn() -> i32>, // offset=32
}
unsafe impl Sync for ipa_rm_create_params {}
const _: [(); 40] = [(); core::mem::size_of::<ipa_rm_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_rm_create_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rm_create_params, name)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_rm_create_params, reg_params)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_rm_create_params, request_resource)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_rm_create_params, release_resource)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rm_register_params {
    pub user_data: *mut core::ffi::c_void, // offset=0
    pub notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, // offset=8
}
unsafe impl Sync for ipa_rm_register_params {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_rm_register_params>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_rm_register_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rm_register_params, user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_rm_register_params, notify_cb)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rm_ut_wq_work_type {
    pub work: work_struct, // offset=0
    pub wq_cmd: u32, // offset=32
    pub resource_name: u32, // offset=36
    pub event: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for ipa_rm_ut_wq_work_type {}
const _: [(); 48] = [(); core::mem::size_of::<ipa_rm_ut_wq_work_type>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_rm_ut_wq_work_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rm_ut_wq_work_type, work)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_rm_ut_wq_work_type, wq_cmd)];
const _: [(); 36] = [(); core::mem::offset_of!(ipa_rm_ut_wq_work_type, resource_name)];
const _: [(); 40] = [(); core::mem::offset_of!(ipa_rm_ut_wq_work_type, event)];

// kernel-abi | clang sizeof=168 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rt_rule {
    pub dst: u32, // offset=0
    _pad_0: [u8; 164],
}
unsafe impl Sync for ipa_rt_rule {}
const _: [(); 168] = [(); core::mem::size_of::<ipa_rt_rule>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_rt_rule>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rt_rule, dst)];

// kernel-abi | clang sizeof=180 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rt_rule_add {
    pub rule: ipa_rt_rule, // offset=0
    pub at_rear: u8, // offset=168
    _pad_0: [u8; 11],
}
unsafe impl Sync for ipa_rt_rule_add {}
const _: [(); 180] = [(); core::mem::size_of::<ipa_rt_rule_add>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_rt_rule_add>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rt_rule_add, rule)];
const _: [(); 168] = [(); core::mem::offset_of!(ipa_rt_rule_add, at_rear)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_rx_intf {
    pub num_props: u32, // offset=0
    _pad_0: [u8; 4],
    pub prop: *mut ipa_ioc_rx_intf_prop, // offset=8
}
unsafe impl Sync for ipa_rx_intf {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_rx_intf>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_rx_intf>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_rx_intf, num_props)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_rx_intf, prop)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_sys_connect_params {
    pub ipa_ep_cfg: ipa_ep_cfg, // offset=0
    pub client: u32, // offset=192
    _pad_0: [u8; 4],
    pub r#priv: *mut core::ffi::c_void, // offset=200
    pub notify: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u64)>, // offset=208
    _pad_1: [u8; 40],
}
unsafe impl Sync for ipa_sys_connect_params {}
const _: [(); 256] = [(); core::mem::size_of::<ipa_sys_connect_params>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_sys_connect_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_sys_connect_params, ipa_ep_cfg)];
const _: [(); 192] = [(); core::mem::offset_of!(ipa_sys_connect_params, client)];
const _: [(); 200] = [(); core::mem::offset_of!(ipa_sys_connect_params, r#priv)];
const _: [(); 208] = [(); core::mem::offset_of!(ipa_sys_connect_params, notify)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_test_config_header {
    pub head_marker: u8, // offset=0
    _pad_0: [u8; 3],
    pub to_ipa_channels_num: i32, // offset=4
    pub to_ipa_channel_config: *mut *mut ipa_channel_config, // offset=8
    pub from_ipa_channels_num: i32, // offset=16
    _pad_1: [u8; 4],
    pub from_ipa_channel_config: *mut *mut ipa_channel_config, // offset=24
    pub tail_marker: u8, // offset=32
    _pad_2: [u8; 7],
}
unsafe impl Sync for ipa_test_config_header {}
const _: [(); 40] = [(); core::mem::size_of::<ipa_test_config_header>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_test_config_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_test_config_header, head_marker)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_test_config_header, to_ipa_channels_num)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_test_config_header, to_ipa_channel_config)];
const _: [(); 16] = [(); core::mem::offset_of!(ipa_test_config_header, from_ipa_channels_num)];
const _: [(); 24] = [(); core::mem::offset_of!(ipa_test_config_header, from_ipa_channel_config)];
const _: [(); 32] = [(); core::mem::offset_of!(ipa_test_config_header, tail_marker)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_test_ep_ctrl {
    pub ipa_ep_suspend: bool, // offset=0
    pub ipa_ep_delay: bool, // offset=1
    _pad_0: [u8; 2],
    pub from_dev_num: i32, // offset=4
}
unsafe impl Sync for ipa_test_ep_ctrl {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_test_ep_ctrl>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_test_ep_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_test_ep_ctrl, ipa_ep_suspend)];
const _: [(); 1] = [(); core::mem::offset_of!(ipa_test_ep_ctrl, ipa_ep_delay)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_test_ep_ctrl, from_dev_num)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_test_holb_config {
    pub client: u32, // offset=0
    pub tmr_val: u32, // offset=4
    pub en: u16, // offset=8
    _pad_0: [u8; 2],
}
unsafe impl Sync for ipa_test_holb_config {}
const _: [(); 12] = [(); core::mem::size_of::<ipa_test_holb_config>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_test_holb_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_test_holb_config, client)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_test_holb_config, tmr_val)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_test_holb_config, en)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_test_reg_suspend_handler {
    pub DevNum: i32, // offset=0
    pub reg: bool, // offset=4
    pub deferred_flag: bool, // offset=5
    _pad_0: [u8; 2],
}
unsafe impl Sync for ipa_test_reg_suspend_handler {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_test_reg_suspend_handler>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_test_reg_suspend_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_test_reg_suspend_handler, DevNum)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_test_reg_suspend_handler, reg)];
const _: [(); 5] = [(); core::mem::offset_of!(ipa_test_reg_suspend_handler, deferred_flag)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_tx_intf {
    pub num_props: u32, // offset=0
    _pad_0: [u8; 4],
    pub prop: *mut ipa_ioc_tx_intf_prop, // offset=8
}
unsafe impl Sync for ipa_tx_intf {}
const _: [(); 16] = [(); core::mem::size_of::<ipa_tx_intf>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_tx_intf>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_tx_intf, num_props)];
const _: [(); 8] = [(); core::mem::offset_of!(ipa_tx_intf, prop)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ipa_tx_meta {
    _pad_0: [u8; 24],
}
unsafe impl Sync for ipa_tx_meta {}
const _: [(); 24] = [(); core::mem::size_of::<ipa_tx_meta>()];
const _: [(); 8] = [(); core::mem::align_of::<ipa_tx_meta>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_tx_suspend_irq_data {
    pub endpoints: [u32; 2], // offset=0
}
unsafe impl Sync for ipa_tx_suspend_irq_data {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_tx_suspend_irq_data>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_tx_suspend_irq_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_tx_suspend_irq_data, endpoints)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ipa_tx_suspend_private_data {
    pub clnt_hdl: u32, // offset=0
    pub gsi_chan_hdl: u32, // offset=4
}
unsafe impl Sync for ipa_tx_suspend_private_data {}
const _: [(); 8] = [(); core::mem::size_of::<ipa_tx_suspend_private_data>()];
const _: [(); 4] = [(); core::mem::align_of::<ipa_tx_suspend_private_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(ipa_tx_suspend_private_data, clnt_hdl)];
const _: [(); 4] = [(); core::mem::offset_of!(ipa_tx_suspend_private_data, gsi_chan_hdl)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kfifo_rec_ptr_2 {
    pub kfifo: __kfifo, // offset=0
}
unsafe impl Sync for kfifo_rec_ptr_2 {}
const _: [(); 24] = [(); core::mem::size_of::<kfifo_rec_ptr_2>()];
const _: [(); 8] = [(); core::mem::align_of::<kfifo_rec_ptr_2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kfifo_rec_ptr_2, kfifo)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct list_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notify_cb_data_st {
    pub exception_kfifo: kfifo_rec_ptr_2, // offset=0
}
unsafe impl Sync for notify_cb_data_st {}
const _: [(); 24] = [(); core::mem::size_of::<notify_cb_data_st>()];
const _: [(); 8] = [(); core::mem::align_of::<notify_cb_data_st>()];
const _: [(); 0] = [(); core::mem::offset_of!(notify_cb_data_st, exception_kfifo)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sk_buff {
    _pad_0: [u8; 112],
    pub len: u32, // offset=112
    _pad_1: [u8; 20],
    pub csum: u32, // offset=136
    _pad_2: [u8; 68],
    pub data: *mut u8, // offset=208
    _pad_3: [u8; 16],
}
unsafe impl Sync for sk_buff {}
const _: [(); 232] = [(); core::mem::size_of::<sk_buff>()];
const _: [(); 8] = [(); core::mem::align_of::<sk_buff>()];
const _: [(); 112] = [(); core::mem::offset_of!(sk_buff, len)];
const _: [(); 136] = [(); core::mem::offset_of!(sk_buff, csum)];
const _: [(); 208] = [(); core::mem::offset_of!(sk_buff, data)];

// kernel-abi | clang sizeof=320 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct skb_shared_info {
    _pad_0: [u8; 320],
}
unsafe impl Sync for skb_shared_info {}
const _: [(); 320] = [(); core::mem::size_of::<skb_shared_info>()];
const _: [(); 8] = [(); core::mem::align_of::<skb_shared_info>()];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct test_context {
    pub dev_num: u32, // offset=0
    _pad_0: [u8; 4],
    pub dev: *mut device, // offset=8
    pub cdev: *mut cdev, // offset=16
    pub rx_channels: [*mut channel_dev; 5], // offset=24
    pub tx_channels: [*mut channel_dev; 5], // offset=64
    pub num_rx_channels: i32, // offset=104
    pub num_tx_channels: i32, // offset=108
    pub configuration_idx: i32, // offset=112
    pub current_configuration_idx: i32, // offset=116
    pub signature: u32, // offset=120
    _pad_1: [u8; 4],
}
unsafe impl Sync for test_context {}
const _: [(); 128] = [(); core::mem::size_of::<test_context>()];
const _: [(); 8] = [(); core::mem::align_of::<test_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(test_context, dev_num)];
const _: [(); 8] = [(); core::mem::offset_of!(test_context, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(test_context, cdev)];
const _: [(); 24] = [(); core::mem::offset_of!(test_context, rx_channels)];
const _: [(); 64] = [(); core::mem::offset_of!(test_context, tx_channels)];
const _: [(); 104] = [(); core::mem::offset_of!(test_context, num_rx_channels)];
const _: [(); 108] = [(); core::mem::offset_of!(test_context, num_tx_channels)];
const _: [(); 112] = [(); core::mem::offset_of!(test_context, configuration_idx)];
const _: [(); 116] = [(); core::mem::offset_of!(test_context, current_configuration_idx)];
const _: [(); 120] = [(); core::mem::offset_of!(test_context, signature)];

// module-local | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct test_endpoint_sys {
    pub xfer_done: completion, // offset=0
    pub gsi_channel_props: gsi_chan_props, // offset=32
    pub gsi_evt_ring_props: gsi_evt_ring_props, // offset=152
    pub gsi_valid: bool, // offset=280
    _pad_0: [u8; 7],
    pub gsi_chan_hdl: u64, // offset=288
    pub gsi_evt_ring_hdl: u64, // offset=296
}
unsafe impl Sync for test_endpoint_sys {}
const _: [(); 304] = [(); core::mem::size_of::<test_endpoint_sys>()];
const _: [(); 8] = [(); core::mem::align_of::<test_endpoint_sys>()];
const _: [(); 0] = [(); core::mem::offset_of!(test_endpoint_sys, xfer_done)];
const _: [(); 32] = [(); core::mem::offset_of!(test_endpoint_sys, gsi_channel_props)];
const _: [(); 152] = [(); core::mem::offset_of!(test_endpoint_sys, gsi_evt_ring_props)];
const _: [(); 280] = [(); core::mem::offset_of!(test_endpoint_sys, gsi_valid)];
const _: [(); 288] = [(); core::mem::offset_of!(test_endpoint_sys, gsi_chan_hdl)];
const _: [(); 296] = [(); core::mem::offset_of!(test_endpoint_sys, gsi_evt_ring_hdl)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

