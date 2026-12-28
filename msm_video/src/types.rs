// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum branch_mem_flags
pub const CLKFLAG_RETAIN_PERIPH: u32 = 0 as u32;
pub const CLKFLAG_NORETAIN_PERIPH: u32 = 1 as u32;
pub const CLKFLAG_RETAIN_MEM: u32 = 2 as u32;
pub const CLKFLAG_NORETAIN_MEM: u32 = 3 as u32;
pub const CLKFLAG_PERIPH_OFF_SET: u32 = 4 as u32;
pub const CLKFLAG_PERIPH_OFF_CLEAR: u32 = 5 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum efuse_purpose
pub const SKU_VERSION: u32 = 0 as u32;

// enum hfi_buffer_type
pub const HFI_BUFFER_BITSTREAM: u32 = 1 as u32;
pub const HFI_BUFFER_RAW: u32 = 2 as u32;
pub const HFI_BUFFER_METADATA: u32 = 3 as u32;
pub const HFI_BUFFER_SUBCACHE: u32 = 4 as u32;
pub const HFI_BUFFER_PARTIAL_DATA: u32 = 5 as u32;
pub const HFI_BUFFER_DPB: u32 = 6 as u32;
pub const HFI_BUFFER_BIN: u32 = 7 as u32;
pub const HFI_BUFFER_LINE: u32 = 8 as u32;
pub const HFI_BUFFER_ARP: u32 = 9 as u32;
pub const HFI_BUFFER_COMV: u32 = 10 as u32;
pub const HFI_BUFFER_NON_COMV: u32 = 11 as u32;
pub const HFI_BUFFER_PERSIST: u32 = 12 as u32;
pub const HFI_BUFFER_VPSS: u32 = 13 as u32;

// enum hfi_ctrl_status_type
pub const HFI_CTRL_NOT_INIT: u32 = 0 as u32;
pub const HFI_CTRL_READY: u32 = 1 as u32;
pub const HFI_CTRL_ERROR_FATAL: u32 = 2 as u32;
pub const HFI_CTRL_ERROR_UC_REGION_NOT_SET: u32 = 4 as u32;
pub const HFI_CTRL_ERROR_HW_FENCE_QUEUE: u32 = 8 as u32;
pub const HFI_CTRL_PC_READY: u32 = 256 as u32;
pub const HFI_CTRL_VCODEC_IDLE: u32 = 1073741824 as u32;

// enum hfi_layer_encoding_type
pub const HFI_HIER_P_SLIDING_WINDOW: u32 = 1 as u32;
pub const HFI_HIER_P_HYBRID_LTR: u32 = 2 as u32;
pub const HFI_HIER_B: u32 = 3 as u32;

// enum hfi_packet_port_type
pub const HFI_PORT_NONE: u32 = 0 as u32;
pub const HFI_PORT_BITSTREAM: u32 = 1 as u32;
pub const HFI_PORT_RAW: u32 = 2 as u32;

// enum hfi_qtbl_status_type
pub const HFI_QTBL_DISABLED: u32 = 0 as u32;
pub const HFI_QTBL_ENABLED: u32 = 1 as u32;

// enum hfi_rate_control
pub const HFI_RC_VBR_CFR: u32 = 0 as u32;
pub const HFI_RC_CBR_CFR: u32 = 1 as u32;
pub const HFI_RC_CQ: u32 = 2 as u32;
pub const HFI_RC_OFF: u32 = 3 as u32;
pub const HFI_RC_CBR_VFR: u32 = 4 as u32;
pub const HFI_RC_LOSSLESS: u32 = 5 as u32;

// enum hfi_reserve_type
pub const HFI_RESERVE_START: u32 = 1 as u32;
pub const HFI_RESERVE_STOP: u32 = 2 as u32;

// enum iommu_domain_cookie_type
pub const IOMMU_COOKIE_NONE: u32 = 0 as u32;
pub const IOMMU_COOKIE_DMA_IOVA: u32 = 1 as u32;
pub const IOMMU_COOKIE_DMA_MSI: u32 = 2 as u32;
pub const IOMMU_COOKIE_FAULT_HANDLER: u32 = 3 as u32;
pub const IOMMU_COOKIE_SVA: u32 = 4 as u32;
pub const IOMMU_COOKIE_IOMMUFD: u32 = 5 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum mmrm_cb_type
pub const MMRM_CLIENT_RESOURCE_VALUE_CHANGE: u32 = 1 as u32;

// enum mmrm_client_priority
pub const MMRM_CLIENT_PRIOR_HIGH: u32 = 1 as u32;
pub const MMRM_CLIENT_PRIOR_LOW: u32 = 2 as u32;

// enum mmrm_client_type
pub const MMRM_CLIENT_CLOCK: u32 = 0 as u32;

// enum msm_memory_pool_type
pub const MSM_MEM_POOL_BUFFER: u32 = 0 as u32;
pub const MSM_MEM_POOL_ALLOC_MAP: u32 = 1 as u32;
pub const MSM_MEM_POOL_TIMESTAMP: u32 = 2 as u32;
pub const MSM_MEM_POOL_DMABUF: u32 = 3 as u32;
pub const MSM_MEM_POOL_PACKET: u32 = 4 as u32;
pub const MSM_MEM_POOL_BUF_TIMER: u32 = 5 as u32;
pub const MSM_MEM_POOL_BUF_STATS: u32 = 6 as u32;
pub const MSM_MEM_POOL_MAX: u32 = 7 as u32;

// enum msm_vidc_allow
pub const MSM_VIDC_DISALLOW: u32 = 0 as u32;
pub const MSM_VIDC_ALLOW: u32 = 1 as u32;
pub const MSM_VIDC_DEFER: u32 = 2 as u32;
pub const MSM_VIDC_DISCARD: u32 = 3 as u32;
pub const MSM_VIDC_IGNORE: u32 = 4 as u32;

// enum msm_vidc_branch_mem_flags
pub const MSM_VIDC_CLKFLAG_RETAIN_PERIPH: u32 = 0 as u32;
pub const MSM_VIDC_CLKFLAG_NORETAIN_PERIPH: u32 = 1 as u32;
pub const MSM_VIDC_CLKFLAG_RETAIN_MEM: u32 = 2 as u32;
pub const MSM_VIDC_CLKFLAG_NORETAIN_MEM: u32 = 3 as u32;
pub const MSM_VIDC_CLKFLAG_PERIPH_OFF_SET: u32 = 4 as u32;
pub const MSM_VIDC_CLKFLAG_PERIPH_OFF_CLEAR: u32 = 5 as u32;

// enum msm_vidc_buffer_attributes
pub const MSM_VIDC_ATTR_DEFERRED: u32 = 1 as u32;
pub const MSM_VIDC_ATTR_READ_ONLY: u32 = 2 as u32;
pub const MSM_VIDC_ATTR_PENDING_RELEASE: u32 = 4 as u32;
pub const MSM_VIDC_ATTR_QUEUED: u32 = 8 as u32;
pub const MSM_VIDC_ATTR_DEQUEUED: u32 = 16 as u32;
pub const MSM_VIDC_ATTR_BUFFER_DONE: u32 = 32 as u32;
pub const MSM_VIDC_ATTR_RELEASE_ELIGIBLE: u32 = 64 as u32;

// enum msm_vidc_buffer_region
pub const MSM_VIDC_REGION_NONE: u32 = 0 as u32;
pub const MSM_VIDC_NON_SECURE: u32 = 1 as u32;
pub const MSM_VIDC_NON_SECURE_PIXEL: u32 = 2 as u32;
pub const MSM_VIDC_SECURE_PIXEL: u32 = 3 as u32;
pub const MSM_VIDC_SECURE_NONPIXEL: u32 = 4 as u32;
pub const MSM_VIDC_SECURE_BITSTREAM: u32 = 5 as u32;
pub const MSM_VIDC_REGION_MAX: u32 = 6 as u32;

// enum msm_vidc_buffer_type
pub const MSM_VIDC_BUF_NONE: u32 = 0 as u32;
pub const MSM_VIDC_BUF_INPUT: u32 = 1 as u32;
pub const MSM_VIDC_BUF_OUTPUT: u32 = 2 as u32;
pub const MSM_VIDC_BUF_INPUT_META: u32 = 3 as u32;
pub const MSM_VIDC_BUF_OUTPUT_META: u32 = 4 as u32;
pub const MSM_VIDC_BUF_READ_ONLY: u32 = 5 as u32;
pub const MSM_VIDC_BUF_INTERFACE_QUEUE: u32 = 6 as u32;
pub const MSM_VIDC_BUF_BIN: u32 = 7 as u32;
pub const MSM_VIDC_BUF_ARP: u32 = 8 as u32;
pub const MSM_VIDC_BUF_COMV: u32 = 9 as u32;
pub const MSM_VIDC_BUF_NON_COMV: u32 = 10 as u32;
pub const MSM_VIDC_BUF_LINE: u32 = 11 as u32;
pub const MSM_VIDC_BUF_DPB: u32 = 12 as u32;
pub const MSM_VIDC_BUF_PERSIST: u32 = 13 as u32;
pub const MSM_VIDC_BUF_VPSS: u32 = 14 as u32;
pub const MSM_VIDC_BUF_PARTIAL_DATA: u32 = 15 as u32;

// enum msm_vidc_codec_type
pub const MSM_VIDC_H264: u32 = 1 as u32;
pub const MSM_VIDC_HEVC: u32 = 2 as u32;
pub const MSM_VIDC_VP9: u32 = 4 as u32;
pub const MSM_VIDC_HEIC: u32 = 8 as u32;
pub const MSM_VIDC_AV1: u32 = 16 as u32;

// enum msm_vidc_color_primaries
pub const MSM_VIDC_PRIMARIES_RESERVED: u32 = 0 as u32;
pub const MSM_VIDC_PRIMARIES_BT709: u32 = 1 as u32;
pub const MSM_VIDC_PRIMARIES_UNSPECIFIED: u32 = 2 as u32;
pub const MSM_VIDC_PRIMARIES_BT470_SYSTEM_M: u32 = 4 as u32;
pub const MSM_VIDC_PRIMARIES_BT470_SYSTEM_BG: u32 = 5 as u32;
pub const MSM_VIDC_PRIMARIES_BT601_525: u32 = 6 as u32;
pub const MSM_VIDC_PRIMARIES_SMPTE_ST240M: u32 = 7 as u32;
pub const MSM_VIDC_PRIMARIES_GENERIC_FILM: u32 = 8 as u32;
pub const MSM_VIDC_PRIMARIES_BT2020: u32 = 9 as u32;
pub const MSM_VIDC_PRIMARIES_SMPTE_ST428_1: u32 = 10 as u32;
pub const MSM_VIDC_PRIMARIES_SMPTE_RP431_2: u32 = 11 as u32;
pub const MSM_VIDC_PRIMARIES_SMPTE_EG431_1: u32 = 12 as u32;
pub const MSM_VIDC_PRIMARIES_SMPTE_EBU_TECH: u32 = 22 as u32;

// enum msm_vidc_colorformat_type
pub const MSM_VIDC_FMT_NONE: u32 = 0 as u32;
pub const MSM_VIDC_FMT_NV12C: u32 = 1 as u32;
pub const MSM_VIDC_FMT_NV12: u32 = 2 as u32;
pub const MSM_VIDC_FMT_NV21: u32 = 4 as u32;
pub const MSM_VIDC_FMT_TP10C: u32 = 8 as u32;
pub const MSM_VIDC_FMT_P010: u32 = 16 as u32;
pub const MSM_VIDC_FMT_RGBA8888C: u32 = 32 as u32;
pub const MSM_VIDC_FMT_RGBA8888: u32 = 64 as u32;
pub const MSM_VIDC_FMT_META: u32 = 2147483648 as u32;

// enum msm_vidc_core_capability_type
pub const CORE_CAP_NONE: u32 = 0 as u32;
pub const ENC_CODECS: u32 = 1 as u32;
pub const DEC_CODECS: u32 = 2 as u32;
pub const MAX_SESSION_COUNT: u32 = 3 as u32;
pub const MAX_NUM_720P_SESSIONS: u32 = 4 as u32;
pub const MAX_NUM_1080P_SESSIONS: u32 = 5 as u32;
pub const MAX_NUM_4K_SESSIONS: u32 = 6 as u32;
pub const MAX_NUM_8K_SESSIONS: u32 = 7 as u32;
pub const MAX_SECURE_SESSION_COUNT: u32 = 8 as u32;
pub const MAX_LOAD: u32 = 9 as u32;
pub const MAX_RT_MBPF: u32 = 10 as u32;
pub const MAX_MBPF: u32 = 11 as u32;
pub const MAX_MBPS: u32 = 12 as u32;
pub const MAX_IMAGE_MBPF: u32 = 13 as u32;
pub const MAX_MBPF_HQ: u32 = 14 as u32;
pub const MAX_MBPS_HQ: u32 = 15 as u32;
pub const MAX_MBPF_B_FRAME: u32 = 16 as u32;
pub const MAX_MBPS_B_FRAME: u32 = 17 as u32;
pub const MAX_MBPS_ALL_INTRA: u32 = 18 as u32;
pub const MAX_ENC_MBPS: u32 = 19 as u32;
pub const MAX_ENH_LAYER_COUNT: u32 = 20 as u32;
pub const NUM_VPP_PIPE: u32 = 21 as u32;
pub const SW_PC: u32 = 22 as u32;
pub const SW_PC_DELAY: u32 = 23 as u32;
pub const FW_UNLOAD: u32 = 24 as u32;
pub const FW_UNLOAD_DELAY: u32 = 25 as u32;
pub const HW_RESPONSE_TIMEOUT: u32 = 26 as u32;
pub const PREFIX_BUF_COUNT_PIX: u32 = 27 as u32;
pub const PREFIX_BUF_SIZE_PIX: u32 = 28 as u32;
pub const PREFIX_BUF_COUNT_NON_PIX: u32 = 29 as u32;
pub const PREFIX_BUF_SIZE_NON_PIX: u32 = 30 as u32;
pub const PAGEFAULT_NON_FATAL: u32 = 31 as u32;
pub const PAGETABLE_CACHING: u32 = 32 as u32;
pub const DCVS: u32 = 33 as u32;
pub const DECODE_BATCH: u32 = 34 as u32;
pub const DECODE_BATCH_TIMEOUT: u32 = 35 as u32;
pub const STATS_TIMEOUT_MS: u32 = 36 as u32;
pub const AV_SYNC_WINDOW_SIZE: u32 = 37 as u32;
pub const CLK_FREQ_THRESHOLD: u32 = 38 as u32;
pub const NON_FATAL_FAULTS: u32 = 39 as u32;
pub const ENC_AUTO_FRAMERATE: u32 = 40 as u32;
pub const DEVICE_CAPS: u32 = 41 as u32;
pub const SUPPORTS_REQUESTS: u32 = 42 as u32;
pub const SUPPORTS_SYNX_FENCE: u32 = 43 as u32;
pub const SSR_TYPE: u32 = 44 as u32;
pub const CORE_CAP_MAX: u32 = 45 as u32;

// enum msm_vidc_core_event_type
pub const CORE_EVENT_NONE: u32 = 1 as u32;
pub const CORE_EVENT_UPDATE_SUB_STATE: u32 = 2 as u32;

// enum msm_vidc_core_state
pub const MSM_VIDC_CORE_DEINIT: u32 = 0 as u32;
pub const MSM_VIDC_CORE_INIT_WAIT: u32 = 1 as u32;
pub const MSM_VIDC_CORE_INIT: u32 = 2 as u32;
pub const MSM_VIDC_CORE_ERROR: u32 = 3 as u32;

// enum msm_vidc_core_sub_state
pub const CORE_SUBSTATE_NONE: u32 = 0 as u32;
pub const CORE_SUBSTATE_POWER_ENABLE: u32 = 1 as u32;
pub const CORE_SUBSTATE_GDSC_HANDOFF: u32 = 2 as u32;
pub const CORE_SUBSTATE_PM_SUSPEND: u32 = 4 as u32;
pub const CORE_SUBSTATE_FW_PWR_CTRL: u32 = 8 as u32;
pub const CORE_SUBSTATE_PAGE_FAULT: u32 = 16 as u32;
pub const CORE_SUBSTATE_CPU_WATCHDOG: u32 = 32 as u32;
pub const CORE_SUBSTATE_VIDEO_UNRESPONSIVE: u32 = 64 as u32;
pub const CORE_SUBSTATE_MAX: u32 = 128 as u32;

// enum msm_vidc_debugfs_event
pub const MSM_VIDC_DEBUGFS_EVENT_ETB: u32 = 0 as u32;
pub const MSM_VIDC_DEBUGFS_EVENT_EBD: u32 = 1 as u32;
pub const MSM_VIDC_DEBUGFS_EVENT_FTB: u32 = 2 as u32;
pub const MSM_VIDC_DEBUGFS_EVENT_FBD: u32 = 3 as u32;

// enum msm_vidc_device_region
pub const MSM_VIDC_DEVICE_REGION_NONE: u32 = 0 as u32;
pub const MSM_VIDC_AON: u32 = 1 as u32;
pub const MSM_VIDC_PROTOCOL_FENCE_CLIENT_VPU: u32 = 2 as u32;
pub const MSM_VIDC_QTIMER: u32 = 3 as u32;
pub const MSM_VIDC_DEVICE_REGION_MAX: u32 = 4 as u32;

// enum msm_vidc_domain_type
pub const MSM_VIDC_ENCODER: u32 = 1 as u32;
pub const MSM_VIDC_DECODER: u32 = 2 as u32;

// enum msm_vidc_event
pub const MSM_VIDC_TRY_FMT: u32 = 0 as u32;
pub const MSM_VIDC_S_FMT: u32 = 1 as u32;
pub const MSM_VIDC_REQBUFS: u32 = 2 as u32;
pub const MSM_VIDC_S_CTRL: u32 = 3 as u32;
pub const MSM_VIDC_STREAMON: u32 = 4 as u32;
pub const MSM_VIDC_STREAMOFF: u32 = 5 as u32;
pub const MSM_VIDC_CMD_START: u32 = 6 as u32;
pub const MSM_VIDC_CMD_STOP: u32 = 7 as u32;
pub const MSM_VIDC_BUF_QUEUE: u32 = 8 as u32;

// enum msm_vidc_inst_capability_flags
pub const CAP_FLAG_NONE: u32 = 0 as u32;
pub const CAP_FLAG_DYNAMIC_ALLOWED: u32 = 1 as u32;
pub const CAP_FLAG_MENU: u32 = 2 as u32;
pub const CAP_FLAG_INPUT_PORT: u32 = 4 as u32;
pub const CAP_FLAG_OUTPUT_PORT: u32 = 8 as u32;
pub const CAP_FLAG_CLIENT_SET: u32 = 16 as u32;
pub const CAP_FLAG_BITMASK: u32 = 32 as u32;
pub const CAP_FLAG_VOLATILE: u32 = 64 as u32;
pub const CAP_FLAG_META: u32 = 128 as u32;

// enum msm_vidc_inst_capability_type
pub const INST_CAP_NONE: u32 = 0 as u32;
pub const META_SEQ_HDR_NAL: u32 = 1 as u32;
pub const META_BITSTREAM_RESOLUTION: u32 = 2 as u32;
pub const META_CROP_OFFSETS: u32 = 3 as u32;
pub const META_DPB_MISR: u32 = 4 as u32;
pub const META_OPB_MISR: u32 = 5 as u32;
pub const META_INTERLACE: u32 = 6 as u32;
pub const META_OUTBUF_FENCE: u32 = 7 as u32;
pub const META_LTR_MARK_USE: u32 = 8 as u32;
pub const META_TIMESTAMP: u32 = 9 as u32;
pub const META_CONCEALED_MB_CNT: u32 = 10 as u32;
pub const META_HIST_INFO: u32 = 11 as u32;
pub const META_PICTURE_TYPE: u32 = 12 as u32;
pub const META_SEI_MASTERING_DISP: u32 = 13 as u32;
pub const META_SEI_CLL: u32 = 14 as u32;
pub const META_HDR10PLUS: u32 = 15 as u32;
pub const META_BUF_TAG: u32 = 16 as u32;
pub const META_DPB_TAG_LIST: u32 = 17 as u32;
pub const META_SUBFRAME_OUTPUT: u32 = 18 as u32;
pub const META_ENC_QP_METADATA: u32 = 19 as u32;
pub const META_DEC_QP_METADATA: u32 = 20 as u32;
pub const META_MAX_NUM_REORDER_FRAMES: u32 = 21 as u32;
pub const META_EVA_STATS: u32 = 22 as u32;
pub const META_ROI_INFO: u32 = 23 as u32;
pub const META_SALIENCY_INFO: u32 = 24 as u32;
pub const META_TRANSCODING_STAT_INFO: u32 = 25 as u32;
pub const META_DOLBY_RPU: u32 = 26 as u32;
pub const META_HDR10_MAX_RGB_INFO: u32 = 27 as u32;
pub const META_VIEW_ID: u32 = 28 as u32;
pub const META_VIEW_PAIR: u32 = 29 as u32;
pub const META_THREE_DIMENSIONAL_REF_DISP_INFO: u32 = 30 as u32;
pub const DRV_VERSION: u32 = 31 as u32;
pub const MIN_FRAME_QP: u32 = 32 as u32;
pub const MAX_FRAME_QP: u32 = 33 as u32;
pub const I_FRAME_QP: u32 = 34 as u32;
pub const P_FRAME_QP: u32 = 35 as u32;
pub const B_FRAME_QP: u32 = 36 as u32;
pub const TIME_DELTA_BASED_RC: u32 = 37 as u32;
pub const CONSTANT_QUALITY: u32 = 38 as u32;
pub const VBV_DELAY: u32 = 39 as u32;
pub const PEAK_BITRATE: u32 = 40 as u32;
pub const ENTROPY_MODE: u32 = 41 as u32;
pub const TRANSFORM_8X8: u32 = 42 as u32;
pub const STAGE: u32 = 43 as u32;
pub const LTR_COUNT: u32 = 44 as u32;
pub const IR_PERIOD: u32 = 45 as u32;
pub const BITRATE_BOOST: u32 = 46 as u32;
pub const BLUR_RESOLUTION: u32 = 47 as u32;
pub const OUTPUT_ORDER: u32 = 48 as u32;
pub const INPUT_BUF_HOST_MAX_COUNT: u32 = 49 as u32;
pub const OUTPUT_BUF_HOST_MAX_COUNT: u32 = 50 as u32;
pub const DELIVERY_MODE: u32 = 51 as u32;
pub const VUI_TIMING_INFO: u32 = 52 as u32;
pub const SLICE_DECODE: u32 = 53 as u32;
pub const INBUF_FENCE_TYPE: u32 = 54 as u32;
pub const OUTBUF_FENCE_TYPE: u32 = 55 as u32;
pub const INBUF_FENCE_DIRECTION: u32 = 56 as u32;
pub const OUTBUF_FENCE_DIRECTION: u32 = 57 as u32;
pub const PROFILE: u32 = 58 as u32;
pub const ENH_LAYER_COUNT: u32 = 59 as u32;
pub const BIT_RATE: u32 = 60 as u32;
pub const LOWLATENCY_MODE: u32 = 61 as u32;
pub const GOP_SIZE: u32 = 62 as u32;
pub const B_FRAME: u32 = 63 as u32;
pub const ALL_INTRA: u32 = 64 as u32;
pub const MIN_QUALITY: u32 = 65 as u32;
pub const CONTENT_ADAPTIVE_CODING: u32 = 66 as u32;
pub const BLUR_TYPES: u32 = 67 as u32;
pub const REQUEST_PREPROCESS: u32 = 68 as u32;
pub const SLICE_MODE: u32 = 69 as u32;
pub const FRAME_WIDTH: u32 = 70 as u32;
pub const LOSSLESS_FRAME_WIDTH: u32 = 71 as u32;
pub const SECURE_FRAME_WIDTH: u32 = 72 as u32;
pub const FRAME_HEIGHT: u32 = 73 as u32;
pub const LOSSLESS_FRAME_HEIGHT: u32 = 74 as u32;
pub const SECURE_FRAME_HEIGHT: u32 = 75 as u32;
pub const PIX_FMTS: u32 = 76 as u32;
pub const MIN_BUFFERS_INPUT: u32 = 77 as u32;
pub const MIN_BUFFERS_OUTPUT: u32 = 78 as u32;
pub const MBPF: u32 = 79 as u32;
pub const BATCH_MBPF: u32 = 80 as u32;
pub const BATCH_FPS: u32 = 81 as u32;
pub const LOSSLESS_MBPF: u32 = 82 as u32;
pub const SECURE_MBPF: u32 = 83 as u32;
pub const FRAME_RATE: u32 = 84 as u32;
pub const OPERATING_RATE: u32 = 85 as u32;
pub const INPUT_RATE: u32 = 86 as u32;
pub const TIMESTAMP_RATE: u32 = 87 as u32;
pub const SCALE_FACTOR: u32 = 88 as u32;
pub const MB_CYCLES_VSP: u32 = 89 as u32;
pub const MB_CYCLES_VPP: u32 = 90 as u32;
pub const MB_CYCLES_LP: u32 = 91 as u32;
pub const MB_CYCLES_FW: u32 = 92 as u32;
pub const MB_CYCLES_FW_VPP: u32 = 93 as u32;
pub const ENC_RING_BUFFER_COUNT: u32 = 94 as u32;
pub const CLIENT_ID: u32 = 95 as u32;
pub const SECURE_MODE: u32 = 96 as u32;
pub const FENCE_ID: u32 = 97 as u32;
pub const FENCE_FD: u32 = 98 as u32;
pub const FENCE_ERROR_DATA_CORRUPT: u32 = 99 as u32;
pub const TS_REORDER: u32 = 100 as u32;
pub const HFLIP: u32 = 101 as u32;
pub const VFLIP: u32 = 102 as u32;
pub const ROTATION: u32 = 103 as u32;
pub const SUPER_FRAME: u32 = 104 as u32;
pub const HEADER_MODE: u32 = 105 as u32;
pub const PREPEND_SPSPPS_TO_IDR: u32 = 106 as u32;
pub const WITHOUT_STARTCODE: u32 = 107 as u32;
pub const NAL_LENGTH_FIELD: u32 = 108 as u32;
pub const REQUEST_I_FRAME: u32 = 109 as u32;
pub const BITRATE_MODE: u32 = 110 as u32;
pub const LOSSLESS: u32 = 111 as u32;
pub const FRAME_SKIP_MODE: u32 = 112 as u32;
pub const FRAME_RC_ENABLE: u32 = 113 as u32;
pub const GOP_CLOSURE: u32 = 114 as u32;
pub const CSC: u32 = 115 as u32;
pub const CSC_CUSTOM_MATRIX: u32 = 116 as u32;
pub const USE_LTR: u32 = 117 as u32;
pub const MARK_LTR: u32 = 118 as u32;
pub const BASELAYER_PRIORITY: u32 = 119 as u32;
pub const IR_TYPE: u32 = 120 as u32;
pub const AU_DELIMITER: u32 = 121 as u32;
pub const GRID_ENABLE: u32 = 122 as u32;
pub const GRID_SIZE: u32 = 123 as u32;
pub const I_FRAME_MIN_QP: u32 = 124 as u32;
pub const P_FRAME_MIN_QP: u32 = 125 as u32;
pub const B_FRAME_MIN_QP: u32 = 126 as u32;
pub const I_FRAME_MAX_QP: u32 = 127 as u32;
pub const P_FRAME_MAX_QP: u32 = 128 as u32;
pub const B_FRAME_MAX_QP: u32 = 129 as u32;
pub const LAYER_TYPE: u32 = 130 as u32;
pub const LAYER_ENABLE: u32 = 131 as u32;
pub const L0_BR: u32 = 132 as u32;
pub const L1_BR: u32 = 133 as u32;
pub const L2_BR: u32 = 134 as u32;
pub const L3_BR: u32 = 135 as u32;
pub const L4_BR: u32 = 136 as u32;
pub const L5_BR: u32 = 137 as u32;
pub const LEVEL: u32 = 138 as u32;
pub const HEVC_TIER: u32 = 139 as u32;
pub const AV1_TIER: u32 = 140 as u32;
pub const DISPLAY_DELAY_ENABLE: u32 = 141 as u32;
pub const DISPLAY_DELAY: u32 = 142 as u32;
pub const CONCEAL_COLOR_8BIT: u32 = 143 as u32;
pub const CONCEAL_COLOR_10BIT: u32 = 144 as u32;
pub const LF_MODE: u32 = 145 as u32;
pub const LF_ALPHA: u32 = 146 as u32;
pub const LF_BETA: u32 = 147 as u32;
pub const SLICE_MAX_BYTES: u32 = 148 as u32;
pub const SLICE_MAX_MB: u32 = 149 as u32;
pub const MB_RC: u32 = 150 as u32;
pub const CHROMA_QP_INDEX_OFFSET: u32 = 151 as u32;
pub const PIPE: u32 = 152 as u32;
pub const POC: u32 = 153 as u32;
pub const MAX_NUM_REORDER_FRAMES: u32 = 154 as u32;
pub const CODED_FRAMES: u32 = 155 as u32;
pub const BIT_DEPTH: u32 = 156 as u32;
pub const CODEC_CONFIG: u32 = 157 as u32;
pub const BITSTREAM_SIZE_OVERWRITE: u32 = 158 as u32;
pub const THUMBNAIL_MODE: u32 = 159 as u32;
pub const DEFAULT_HEADER: u32 = 160 as u32;
pub const RAP_FRAME: u32 = 161 as u32;
pub const SEQ_CHANGE_AT_SYNC_FRAME: u32 = 162 as u32;
pub const QUALITY_MODE: u32 = 163 as u32;
pub const PRIORITY: u32 = 164 as u32;
pub const FIRMWARE_PRIORITY_OFFSET: u32 = 165 as u32;
pub const CRITICAL_PRIORITY: u32 = 166 as u32;
pub const RESERVE_DURATION: u32 = 167 as u32;
pub const FILM_GRAIN: u32 = 168 as u32;
pub const SUPER_BLOCK: u32 = 169 as u32;
pub const DRAP: u32 = 170 as u32;
pub const ENC_IP_CR: u32 = 171 as u32;
pub const COMPLEXITY: u32 = 172 as u32;
pub const CABAC_MAX_BITRATE: u32 = 173 as u32;
pub const CAVLC_MAX_BITRATE: u32 = 174 as u32;
pub const ALLINTRA_MAX_BITRATE: u32 = 175 as u32;
pub const LOWLATENCY_MAX_BITRATE: u32 = 176 as u32;
pub const LAST_FLAG_EVENT_ENABLE: u32 = 177 as u32;
pub const NUM_COMV: u32 = 178 as u32;
pub const SIGNAL_COLOR_INFO: u32 = 179 as u32;
pub const OPEN_GOP: u32 = 180 as u32;
pub const CAPTURE_DATA_OFFSET: u32 = 181 as u32;
pub const INST_CAP_MAX: u32 = 182 as u32;

// enum msm_vidc_matrix_coefficients
pub const MSM_VIDC_MATRIX_COEFF_SRGB_SMPTE_ST428_1: u32 = 0 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT709: u32 = 1 as u32;
pub const MSM_VIDC_MATRIX_COEFF_UNSPECIFIED: u32 = 2 as u32;
pub const MSM_VIDC_MATRIX_COEFF_RESERVED: u32 = 3 as u32;
pub const MSM_VIDC_MATRIX_COEFF_FCC_TITLE_47: u32 = 4 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT470_SYS_BG_OR_BT601_625: u32 = 5 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT601_525_BT1358_525_OR_625: u32 = 6 as u32;
pub const MSM_VIDC_MATRIX_COEFF_SMPTE_ST240: u32 = 7 as u32;
pub const MSM_VIDC_MATRIX_COEFF_YCGCO: u32 = 8 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT2020_NON_CONSTANT: u32 = 9 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT2020_CONSTANT: u32 = 10 as u32;
pub const MSM_VIDC_MATRIX_COEFF_SMPTE_ST2085: u32 = 11 as u32;
pub const MSM_VIDC_MATRIX_COEFF_SMPTE_CHROM_DERV_NON_CONSTANT: u32 = 12 as u32;
pub const MSM_VIDC_MATRIX_COEFF_SMPTE_CHROM_DERV_CONSTANT: u32 = 13 as u32;
pub const MSM_VIDC_MATRIX_COEFF_BT2100: u32 = 14 as u32;

// enum msm_vidc_port_type
pub const INPUT_PORT: u32 = 0 as u32;
pub const OUTPUT_PORT: u32 = 1 as u32;
pub const INPUT_META_PORT: u32 = 2 as u32;
pub const OUTPUT_META_PORT: u32 = 3 as u32;
pub const PORT_NONE: u32 = 4 as u32;
pub const MAX_PORT: u32 = 5 as u32;

// enum msm_vidc_power_mode
pub const VIDC_POWER_NORMAL: u32 = 0 as u32;
pub const VIDC_POWER_LOW: u32 = 1 as u32;
pub const VIDC_POWER_TURBO: u32 = 2 as u32;

// enum msm_vidc_ssr_trigger_type
pub const SSR_ERR_FATAL: u32 = 1 as u32;
pub const SSR_SW_DIV_BY_ZERO: u32 = 2 as u32;
pub const SSR_HW_WDOG_IRQ: u32 = 3 as u32;

// enum msm_vidc_stability_trigger_type
pub const STABILITY_VCODEC_HUNG: u32 = 1 as u32;
pub const STABILITY_ENC_BUFFER_FULL: u32 = 2 as u32;

// enum msm_vidc_state
pub const MSM_VIDC_OPEN: u32 = 0 as u32;
pub const MSM_VIDC_INPUT_STREAMING: u32 = 1 as u32;
pub const MSM_VIDC_OUTPUT_STREAMING: u32 = 2 as u32;
pub const MSM_VIDC_STREAMING: u32 = 3 as u32;
pub const MSM_VIDC_CLOSE: u32 = 4 as u32;
pub const MSM_VIDC_ERROR: u32 = 5 as u32;

// enum msm_vidc_sub_state
pub const MSM_VIDC_DRAIN: u32 = 1 as u32;
pub const MSM_VIDC_DRC: u32 = 2 as u32;
pub const MSM_VIDC_DRAIN_LAST_BUFFER: u32 = 4 as u32;
pub const MSM_VIDC_DRC_LAST_BUFFER: u32 = 8 as u32;
pub const MSM_VIDC_INPUT_PAUSE: u32 = 16 as u32;
pub const MSM_VIDC_OUTPUT_PAUSE: u32 = 32 as u32;
pub const MSM_VIDC_FIRST_IPSC: u32 = 64 as u32;

// enum msm_vidc_transfer_characteristics
pub const MSM_VIDC_TRANSFER_RESERVED: u32 = 0 as u32;
pub const MSM_VIDC_TRANSFER_BT709: u32 = 1 as u32;
pub const MSM_VIDC_TRANSFER_UNSPECIFIED: u32 = 2 as u32;
pub const MSM_VIDC_TRANSFER_BT470_SYSTEM_M: u32 = 4 as u32;
pub const MSM_VIDC_TRANSFER_BT470_SYSTEM_BG: u32 = 5 as u32;
pub const MSM_VIDC_TRANSFER_BT601_525_OR_625: u32 = 6 as u32;
pub const MSM_VIDC_TRANSFER_SMPTE_ST240M: u32 = 7 as u32;
pub const MSM_VIDC_TRANSFER_LINEAR: u32 = 8 as u32;
pub const MSM_VIDC_TRANSFER_LOG_100_1: u32 = 9 as u32;
pub const MSM_VIDC_TRANSFER_LOG_SQRT: u32 = 10 as u32;
pub const MSM_VIDC_TRANSFER_XVYCC: u32 = 11 as u32;
pub const MSM_VIDC_TRANSFER_BT1361_0: u32 = 12 as u32;
pub const MSM_VIDC_TRANSFER_SRGB_SYCC: u32 = 13 as u32;
pub const MSM_VIDC_TRANSFER_BT2020_14: u32 = 14 as u32;
pub const MSM_VIDC_TRANSFER_BT2020_15: u32 = 15 as u32;
pub const MSM_VIDC_TRANSFER_SMPTE_ST2084_PQ: u32 = 16 as u32;
pub const MSM_VIDC_TRANSFER_SMPTE_ST428_1: u32 = 17 as u32;
pub const MSM_VIDC_TRANSFER_BT2100_2_HLG: u32 = 18 as u32;
pub const MSM_VIDC_TRANSFER_CUSTLOG: u32 = 254 as u32;

// enum probe_type
pub const PROBE_DEFAULT_STRATEGY: u32 = 0 as u32;
pub const PROBE_PREFER_ASYNCHRONOUS: u32 = 1 as u32;
pub const PROBE_FORCE_SYNCHRONOUS: u32 = 2 as u32;

// enum profiling_points
pub const FRAME_PROCESSING: u32 = 0 as u32;
pub const MAX_PROFILING_POINTS: u32 = 1 as u32;

// enum reset_state
pub const INIT: u32 = 1 as u32;
pub const ASSERT: u32 = 2 as u32;
pub const DEASSERT: u32 = 3 as u32;

// enum signal_session_response
pub const SIGNAL_CMD_STOP_INPUT: u32 = 0 as u32;
pub const SIGNAL_CMD_STOP_OUTPUT: u32 = 1 as u32;
pub const SIGNAL_CMD_CLOSE: u32 = 2 as u32;
pub const MAX_SIGNAL: u32 = 3 as u32;

// enum tzbsp_video_state
pub const TZBSP_VIDEO_STATE_SUSPEND: u32 = 0 as u32;
pub const TZBSP_VIDEO_STATE_RESUME: u32 = 1 as u32;
pub const TZBSP_VIDEO_STATE_RESTORE_THRESHOLD: u32 = 2 as u32;

// enum v4l2_buf_type
pub const V4L2_BUF_TYPE_VIDEO_CAPTURE: u32 = 1 as u32;
pub const V4L2_BUF_TYPE_VIDEO_OUTPUT: u32 = 2 as u32;
pub const V4L2_BUF_TYPE_VIDEO_OVERLAY: u32 = 3 as u32;
pub const V4L2_BUF_TYPE_VBI_CAPTURE: u32 = 4 as u32;
pub const V4L2_BUF_TYPE_VBI_OUTPUT: u32 = 5 as u32;
pub const V4L2_BUF_TYPE_SLICED_VBI_CAPTURE: u32 = 6 as u32;
pub const V4L2_BUF_TYPE_SLICED_VBI_OUTPUT: u32 = 7 as u32;
pub const V4L2_BUF_TYPE_VIDEO_OUTPUT_OVERLAY: u32 = 8 as u32;
pub const V4L2_BUF_TYPE_VIDEO_CAPTURE_MPLANE: u32 = 9 as u32;
pub const V4L2_BUF_TYPE_VIDEO_OUTPUT_MPLANE: u32 = 10 as u32;
pub const V4L2_BUF_TYPE_SDR_CAPTURE: u32 = 11 as u32;
pub const V4L2_BUF_TYPE_SDR_OUTPUT: u32 = 12 as u32;
pub const V4L2_BUF_TYPE_META_CAPTURE: u32 = 13 as u32;
pub const V4L2_BUF_TYPE_META_OUTPUT: u32 = 14 as u32;
pub const V4L2_BUF_TYPE_PRIVATE: u32 = 128 as u32;

// enum v4l2_ctrl_type
pub const V4L2_CTRL_TYPE_INTEGER: u32 = 1 as u32;
pub const V4L2_CTRL_TYPE_BOOLEAN: u32 = 2 as u32;
pub const V4L2_CTRL_TYPE_MENU: u32 = 3 as u32;
pub const V4L2_CTRL_TYPE_BUTTON: u32 = 4 as u32;
pub const V4L2_CTRL_TYPE_INTEGER64: u32 = 5 as u32;
pub const V4L2_CTRL_TYPE_CTRL_CLASS: u32 = 6 as u32;
pub const V4L2_CTRL_TYPE_STRING: u32 = 7 as u32;
pub const V4L2_CTRL_TYPE_BITMASK: u32 = 8 as u32;
pub const V4L2_CTRL_TYPE_INTEGER_MENU: u32 = 9 as u32;
pub const V4L2_CTRL_COMPOUND_TYPES: u32 = 256 as u32;
pub const V4L2_CTRL_TYPE_U8: u32 = 256 as u32;
pub const V4L2_CTRL_TYPE_U16: u32 = 257 as u32;
pub const V4L2_CTRL_TYPE_U32: u32 = 258 as u32;
pub const V4L2_CTRL_TYPE_AREA: u32 = 262 as u32;
pub const V4L2_CTRL_TYPE_RECT: u32 = 263 as u32;
pub const V4L2_CTRL_TYPE_HDR10_CLL_INFO: u32 = 272 as u32;
pub const V4L2_CTRL_TYPE_HDR10_MASTERING_DISPLAY: u32 = 273 as u32;
pub const V4L2_CTRL_TYPE_H264_SPS: u32 = 512 as u32;
pub const V4L2_CTRL_TYPE_H264_PPS: u32 = 513 as u32;
pub const V4L2_CTRL_TYPE_H264_SCALING_MATRIX: u32 = 514 as u32;
pub const V4L2_CTRL_TYPE_H264_SLICE_PARAMS: u32 = 515 as u32;
pub const V4L2_CTRL_TYPE_H264_DECODE_PARAMS: u32 = 516 as u32;
pub const V4L2_CTRL_TYPE_H264_PRED_WEIGHTS: u32 = 517 as u32;
pub const V4L2_CTRL_TYPE_FWHT_PARAMS: u32 = 544 as u32;
pub const V4L2_CTRL_TYPE_VP8_FRAME: u32 = 576 as u32;
pub const V4L2_CTRL_TYPE_MPEG2_QUANTISATION: u32 = 592 as u32;
pub const V4L2_CTRL_TYPE_MPEG2_SEQUENCE: u32 = 593 as u32;
pub const V4L2_CTRL_TYPE_MPEG2_PICTURE: u32 = 594 as u32;
pub const V4L2_CTRL_TYPE_VP9_COMPRESSED_HDR: u32 = 608 as u32;
pub const V4L2_CTRL_TYPE_VP9_FRAME: u32 = 609 as u32;
pub const V4L2_CTRL_TYPE_HEVC_SPS: u32 = 624 as u32;
pub const V4L2_CTRL_TYPE_HEVC_PPS: u32 = 625 as u32;
pub const V4L2_CTRL_TYPE_HEVC_SLICE_PARAMS: u32 = 626 as u32;
pub const V4L2_CTRL_TYPE_HEVC_SCALING_MATRIX: u32 = 627 as u32;
pub const V4L2_CTRL_TYPE_HEVC_DECODE_PARAMS: u32 = 628 as u32;
pub const V4L2_CTRL_TYPE_HEVC_EXT_SPS_ST_RPS: u32 = 629 as u32;
pub const V4L2_CTRL_TYPE_HEVC_EXT_SPS_LT_RPS: u32 = 630 as u32;
pub const V4L2_CTRL_TYPE_AV1_SEQUENCE: u32 = 640 as u32;
pub const V4L2_CTRL_TYPE_AV1_TILE_GROUP_ENTRY: u32 = 641 as u32;
pub const V4L2_CTRL_TYPE_AV1_FRAME: u32 = 642 as u32;
pub const V4L2_CTRL_TYPE_AV1_FILM_GRAIN: u32 = 643 as u32;

// enum vb2_buffer_state
pub const VB2_BUF_STATE_DEQUEUED: u32 = 0 as u32;
pub const VB2_BUF_STATE_IN_REQUEST: u32 = 1 as u32;
pub const VB2_BUF_STATE_PREPARING: u32 = 2 as u32;
pub const VB2_BUF_STATE_QUEUED: u32 = 3 as u32;
pub const VB2_BUF_STATE_ACTIVE: u32 = 4 as u32;
pub const VB2_BUF_STATE_DONE: u32 = 5 as u32;
pub const VB2_BUF_STATE_ERROR: u32 = 6 as u32;

// enum vfl_devnode_direction
pub const VFL_DIR_RX: u32 = 0 as u32;
pub const VFL_DIR_TX: u32 = 1 as u32;
pub const VFL_DIR_M2M: u32 = 2 as u32;

// enum vfl_devnode_type
pub const VFL_TYPE_VIDEO: u32 = 0 as u32;
pub const VFL_TYPE_VBI: u32 = 1 as u32;
pub const VFL_TYPE_RADIO: u32 = 2 as u32;
pub const VFL_TYPE_SUBDEV: u32 = 3 as u32;
pub const VFL_TYPE_SDR: u32 = 4 as u32;
pub const VFL_TYPE_TOUCH: u32 = 5 as u32;
pub const VFL_TYPE_MAX: u32 = 6 as u32;

// enum vidc_bus_type
pub const PERF: u32 = 0 as u32;
pub const DDR: u32 = 1 as u32;
pub const LLCC: u32 = 2 as u32;

// enum vidc_msg_prio_fw
pub const FW_LOW: u32 = 1 as u32;
pub const FW_MED: u32 = 2 as u32;
pub const FW_HIGH: u32 = 4 as u32;
pub const FW_ERROR: u32 = 8 as u32;
pub const FW_FATAL: u32 = 16 as u32;
pub const FW_PERF: u32 = 32 as u32;
pub const FW_CACHE_LOW: u32 = 256 as u32;
pub const FW_CACHE_MED: u32 = 512 as u32;
pub const FW_CACHE_HIGH: u32 = 1024 as u32;
pub const FW_CACHE_ERROR: u32 = 2048 as u32;
pub const FW_CACHE_FATAL: u32 = 4096 as u32;
pub const FW_CACHE_PERF: u32 = 8192 as u32;
pub const FW_PRINTK: u32 = 268435456 as u32;
pub const FW_FTRACE: u32 = 536870912 as u32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_07c0b08ab0dd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_07c0b08ab0dd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_07c0b08ab0dd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_07c0b08ab0dd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_07c0b092828b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_07c0b092828b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_07c0b092828b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_07c0b092828b>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0c2c70f6aada {
    pub desc: mmrm_clk_client_desc,
    pub _kforge_size_pad: [u8; 152],
}
unsafe impl Sync for __anon_rec_0c2c70f6aada {}
const _: [(); 152] = [(); core::mem::size_of::<__anon_rec_0c2c70f6aada>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0c2c70f6aada>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0e9b1b9a1d1a {
    pub vsp_read: u64, // offset=0
    pub vsp_write: u64, // offset=8
    pub collocated_read: u64, // offset=16
    pub collocated_write: u64, // offset=24
    pub dpb_read: u64, // offset=32
    pub dpb_write: u64, // offset=40
    pub opb_read: u64, // offset=48
    pub opb_write: u64, // offset=56
    pub line_buffer_read: u64, // offset=64
    pub line_buffer_write: u64, // offset=72
    pub total: u64, // offset=80
}
unsafe impl Sync for __anon_rec_0e9b1b9a1d1a {}
const _: [(); 88] = [(); core::mem::size_of::<__anon_rec_0e9b1b9a1d1a>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0e9b1b9a1d1a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, vsp_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, vsp_write)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, collocated_read)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, collocated_write)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, dpb_read)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, dpb_write)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, opb_read)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, opb_write)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, line_buffer_read)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, line_buffer_write)];
const _: [(); 80] = [(); core::mem::offset_of!(__anon_rec_0e9b1b9a1d1a, total)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1361016b5139 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1361016b5139 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1361016b5139>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1361016b5139>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1361017322e7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1361017322e7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1361017322e7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1361017322e7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_18d762487694 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_18d762487694 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_18d762487694>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_18d762487694>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_18d762504842 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_18d762504842 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_18d762504842>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_18d762504842>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_18d7626d2ea8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_18d7626d2ea8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_18d7626d2ea8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_18d7626d2ea8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d60e39846ad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d60e39846ad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d60e39846ad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d60e39846ad>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d60e3a48409 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d60e3a48409 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d60e3a48409>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d60e3a48409>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1d60e3b52d13 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1d60e3b52d13 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1d60e3b52d13>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1d60e3b52d13>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_222e45a4956e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_222e45a4956e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_222e45a4956e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_222e45a4956e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_222e45a9011c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_222e45a9011c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_222e45a9011c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_222e45a9011c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_22d74481268d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_22d74481268d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_22d74481268d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_22d74481268d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_22d74485923b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_22d74485923b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_22d74485923b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_22d74485923b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_22d7449e0cf3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_22d7449e0cf3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_22d7449e0cf3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_22d7449e0cf3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_22d7449e8fca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_22d7449e8fca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_22d7449e8fca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_22d7449e8fca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879b6dbb7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879b6dbb7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879b6dbb7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879b6dbb7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879b75e8e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879b75e8e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879b75e8e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879b75e8e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879c784c1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879c784c1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879c784c1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879c784c1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879c80798 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879c80798 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879c80798>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879c80798>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879cbf06f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879cbf06f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879cbf06f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879cbf06f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_235879cfd946 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_235879cfd946 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_235879cfd946>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_235879cfd946>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_2703abc5bdfe {
    pub fd: i32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_2703abc5bdfe {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_2703abc5bdfe>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_2703abc5bdfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30c0b458f5e4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30c0b458f5e4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30c0b458f5e4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30c0b458f5e4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30c0b45d6192 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30c0b45d6192 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30c0b45d6192>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30c0b45d6192>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30c0b4653340 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30c0b4653340 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30c0b4653340>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30c0b4653340>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30c0b4699eee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30c0b4699eee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30c0b4699eee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30c0b4699eee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30c0b48219a6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30c0b48219a6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30c0b48219a6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30c0b48219a6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_36b84ba54b1d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_36b84ba54b1d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_36b84ba54b1d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_36b84ba54b1d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_36b84ba5cdf4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_36b84ba5cdf4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_36b84ba5cdf4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_36b84ba5cdf4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_36b84bb20b50 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_36b84bb20b50 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_36b84bb20b50>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_36b84bb20b50>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_36b84bbe48ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_36b84bbe48ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_36b84bbe48ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_36b84bbe48ac>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_374989e6ea4f {
    pub pts: u64, // offset=0
}
unsafe impl Sync for __anon_rec_374989e6ea4f {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_374989e6ea4f>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_374989e6ea4f>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_374989e6ea4f, pts)];

// kernel-abi | clang sizeof=200 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_3dc4e2aaf5d2 {
    pub output: v4l2_outputparm,
    pub capture: v4l2_captureparm,
    pub _kforge_size_pad: [u8; 200],
}
unsafe impl Sync for __anon_rec_3dc4e2aaf5d2 {}
const _: [(); 200] = [(); core::mem::size_of::<__anon_rec_3dc4e2aaf5d2>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_3dc4e2aaf5d2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b2e4aca413d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b2e4aca413d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b2e4aca413d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b2e4aca413d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b2e4ad212eb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b2e4ad212eb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b2e4ad212eb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b2e4ad212eb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b2e4adaea47 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b2e4adaea47 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b2e4adaea47>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b2e4adaea47>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749bb643d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749bb643d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749bb643d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749bb643d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749bf4d14 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749bf4d14 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749bf4d14>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749bf4d14>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749cc0d47 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749cc0d47 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749cc0d47>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749cc0d47>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749cff61e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749cff61e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749cff61e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749cff61e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749e487ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749e487ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749e487ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749e487ff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4bd749e870d6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4bd749e870d6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4bd749e870d6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4bd749e870d6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c587eb2e0ed {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c587eb2e0ed {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c587eb2e0ed>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c587eb2e0ed>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c587eb74c9b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c587eb74c9b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c587eb74c9b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c587eb74c9b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4c587ebbb849 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4c587ebbb849 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4c587ebbb849>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4c587ebbb849>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59c0b992b0bd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59c0b992b0bd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59c0b992b0bd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59c0b992b0bd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59c0b9af9723 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59c0b9af9723 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59c0b9af9723>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59c0b9af9723>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59c0b9b86e7f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59c0b9b86e7f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59c0b9b86e7f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59c0b9b86e7f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f787ea9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f787ea9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f787ea9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f787ea9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f7c6780 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f7c6780 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f7c6780>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f7c6780>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f805057 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f805057 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f805057>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f805057>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f80d32e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f80d32e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f80d32e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f80d32e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f90f961 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f90f961 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f90f961>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f90f961>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fb84f94e238 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5fb84f94e238 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5fb84f94e238>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5fb84f94e238>()];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6b7ee1d0aa0e {
    pub vsp_read: u64, // offset=0
    pub vsp_write: u64, // offset=8
    pub collocated_read: u64, // offset=16
    pub collocated_write: u64, // offset=24
    pub dpb_read: u64, // offset=32
    pub dpb_write: u64, // offset=40
    pub opb_read: u64, // offset=48
    pub opb_write: u64, // offset=56
    pub line_buffer_read: u64, // offset=64
    pub line_buffer_write: u64, // offset=72
    pub total: u64, // offset=80
}
unsafe impl Sync for __anon_rec_6b7ee1d0aa0e {}
const _: [(); 88] = [(); core::mem::size_of::<__anon_rec_6b7ee1d0aa0e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6b7ee1d0aa0e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, vsp_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, vsp_write)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, collocated_read)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, collocated_write)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, dpb_read)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, dpb_write)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, opb_read)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, opb_write)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, line_buffer_read)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, line_buffer_write)];
const _: [(); 80] = [(); core::mem::offset_of!(__anon_rec_6b7ee1d0aa0e, total)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_74950dc0ceef {
    pub speed: i32, // offset=0
    pub format: u32, // offset=4
}
unsafe impl Sync for __anon_rec_74950dc0ceef {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_74950dc0ceef>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_74950dc0ceef>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_74950dc0ceef, speed)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_74950dc0ceef, format)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_74d74f16712a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_74d74f16712a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_74d74f16712a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_74d74f16712a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_755884125988 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_755884125988 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_755884125988>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_755884125988>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7587e9b40fde {
    pub ref_read_crcb: u64, // offset=0
    pub line_buffer: u64, // offset=8
    pub total: u64, // offset=16
}
unsafe impl Sync for __anon_rec_7587e9b40fde {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_7587e9b40fde>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7587e9b40fde>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_7587e9b40fde, ref_read_crcb)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_7587e9b40fde, line_buffer)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_7587e9b40fde, total)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78c0dcac3655 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78c0dcac3655 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78c0dcac3655>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78c0dcac3655>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78c0dcb0a203 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78c0dcb0a203 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78c0dcb0a203>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78c0dcb0a203>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78c0dcb50db1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78c0dcb50db1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78c0dcb50db1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78c0dcb50db1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78c0dcbcdf5f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78c0dcbcdf5f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78c0dcbcdf5f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78c0dcbcdf5f>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78f0cb6950da {
    pub dpb_read: u64, // offset=0
    pub line_buffer_read: u64, // offset=8
    pub line_buffer_write: u64, // offset=16
    pub total: u64, // offset=24
}
unsafe impl Sync for __anon_rec_78f0cb6950da {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_78f0cb6950da>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_78f0cb6950da>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_78f0cb6950da, dpb_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_78f0cb6950da, line_buffer_read)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_78f0cb6950da, line_buffer_write)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_78f0cb6950da, total)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7a0d6a90b4fe {
    pub ref_read_crcb: u64, // offset=0
    pub line_buffer: u64, // offset=8
    pub total: u64, // offset=16
}
unsafe impl Sync for __anon_rec_7a0d6a90b4fe {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_7a0d6a90b4fe>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_7a0d6a90b4fe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_7a0d6a90b4fe, ref_read_crcb)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_7a0d6a90b4fe, line_buffer)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_7a0d6a90b4fe, total)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82c0bee56925 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82c0bee56925 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82c0bee56925>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82c0bee56925>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82c0beedbdaa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82c0beedbdaa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82c0beedbdaa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82c0beedbdaa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82c0bef22958 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82c0bef22958 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82c0bef22958>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82c0bef22958>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82c0bef6122f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82c0bef6122f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82c0bef6122f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82c0bef6122f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82c0bef9fb06 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82c0bef9fb06 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82c0bef9fb06>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82c0bef9fb06>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_88b854ae50ab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_88b854ae50ab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_88b854ae50ab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_88b854ae50ab>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_88b854b62259 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_88b854b62259 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_88b854b62259>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_88b854b62259>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_88b854ba8e07 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_88b854ba8e07 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_88b854ba8e07>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_88b854ba8e07>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_88c995b27854 {
    pub bpp: i32, // offset=0
    _pad_0: [u8; 4],
    pub ratio: u64, // offset=8
}
unsafe impl Sync for __anon_rec_88c995b27854 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_88c995b27854>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_88c995b27854>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_88c995b27854, bpp)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_88c995b27854, ratio)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8916d81e0baf {
    pub height: i32, // offset=0
    pub width: i32, // offset=4
}
unsafe impl Sync for __anon_rec_8916d81e0baf {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_8916d81e0baf>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8916d81e0baf>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8916d81e0baf, height)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_8916d81e0baf, width)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8b9f67ff3f87 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8b9f67ff3f87 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8b9f67ff3f87>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8b9f67ff3f87>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8b9f6803ab35 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8b9f6803ab35 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8b9f6803ab35>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8b9f6803ab35>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8b9f680816e3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8b9f680816e3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8b9f680816e3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8b9f680816e3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8b9f680fe891 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8b9f680fe891 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8b9f680fe891>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8b9f680fe891>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8b9f6814543f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8b9f6814543f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8b9f6814543f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8b9f6814543f>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_8cf64ca21906 {
    pub src_change: v4l2_event_src_change,
    pub _kforge_size_pad: [u8; 64],
}
unsafe impl Sync for __anon_rec_8cf64ca21906 {}
const _: [(); 64] = [(); core::mem::size_of::<__anon_rec_8cf64ca21906>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_8cf64ca21906>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e610fba4efc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e610fba4efc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e610fba4efc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e610fba4efc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e610fbe37d3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e610fbe37d3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e610fbe37d3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e610fbe37d3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e610fc60981 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e610fc60981 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e610fc60981>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e610fc60981>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e610fc68c58 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e610fc68c58 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e610fc68c58>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e610fc68c58>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e610fce5e06 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8e610fce5e06 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8e610fce5e06>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8e610fce5e06>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9860f1e6c199 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9860f1e6c199 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9860f1e6c199>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9860f1e6c199>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9860f1f2fef5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9860f1f2fef5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9860f1f2fef5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9860f1f2fef5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9860f1f76aa3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9860f1f76aa3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9860f1f76aa3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9860f1f76aa3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9860f203a7ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9860f203a7ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9860f203a7ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9860f203a7ff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9dd754436bd0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9dd754436bd0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9dd754436bd0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9dd754436bd0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9dd7545414da {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9dd7545414da {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9dd7545414da>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9dd7545414da>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9e5887b77acd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9e5887b77acd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9e5887b77acd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9e5887b77acd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9e5887bbe67b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9e5887bbe67b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9e5887bbe67b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9e5887bbe67b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9e5887e09e8f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9e5887e09e8f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9e5887e09e8f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9e5887e09e8f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a19728b5d5d5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a19728b5d5d5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a19728b5d5d5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a19728b5d5d5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a19728bda783 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a19728bda783 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a19728bda783>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a19728bda783>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a19728c21331 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a19728c21331 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a19728c21331>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a19728c21331>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a19728c67edf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a19728c67edf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a19728c67edf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a19728c67edf>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1c0e1a452b4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1c0e1a452b4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1c0e1a452b4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1c0e1a452b4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1c0e1b09010 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1c0e1b09010 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1c0e1b09010>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1c0e1b09010>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1c0e1b4fbbe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1c0e1b4fbbe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1c0e1b4fbbe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1c0e1b4fbbe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1c0e1bccd6c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1c0e1bccd6c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1c0e1bccd6c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1c0e1bccd6c>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_a928f7c37db2 {
    pub pix_mp: v4l2_pix_format_mplane,
    pub meta: v4l2_meta_format,
    pub _kforge_size_pad: [u8; 200],
}
unsafe impl Sync for __anon_rec_a928f7c37db2 {}
const _: [(); 200] = [(); core::mem::size_of::<__anon_rec_a928f7c37db2>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_a928f7c37db2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abc0c41bbdfe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abc0c41bbdfe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abc0c41bbdfe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abc0c41bbdfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abc0c4304fdf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abc0c4304fdf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abc0c4304fdf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abc0c4304fdf>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ade2084cd0a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ade2084cd0a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ade2084cd0a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ade2084cd0a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ade20850b980 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ade20850b980 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ade20850b980>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ade20850b980>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ade20861628a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ade20861628a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ade20861628a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ade20861628a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b1b859ec7732 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b1b859ec7732 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b1b859ec7732>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b1b859ec7732>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b76114adffad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b76114adffad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b76114adffad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b76114adffad>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b76114ca633c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b76114ca633c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b76114ca633c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b76114ca633c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c160f731257c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c160f731257c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c160f731257c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c160f731257c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c160f7350e53 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c160f7350e53 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c160f7350e53>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c160f7350e53>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c160f735912a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c160f735912a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c160f735912a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c160f735912a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c160f7397a01 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c160f7397a01 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c160f7397a01>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c160f7397a01>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c6d7580e4ad7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c6d7580e4ad7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c6d7580e4ad7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c6d7580e4ad7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c6d7581a8833 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c6d7581a8833 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c6d7581a8833>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c6d7581a8833>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c6d7581ef3e1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c6d7581ef3e1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c6d7581ef3e1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c6d7581ef3e1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c6d75826c58f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c6d75826c58f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c6d75826c58f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c6d75826c58f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c7588cf98a2b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c7588cf98a2b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c7588cf98a2b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c7588cf98a2b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c7588d0e9ee3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c7588d0e9ee3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c7588d0e9ee3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c7588d0e9ee3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c7588d167091 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c7588d167091 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c7588d167091>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c7588d167091>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c7588d1adc3f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c7588d1adc3f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c7588d1adc3f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c7588d1adc3f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ca972dc66cec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ca972dc66cec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ca972dc66cec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ca972dc66cec>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4c0c917405d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4c0c917405d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4c0c917405d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4c0c917405d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4c0c9237db9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4c0c9237db9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4c0c9237db9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4c0c9237db9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4c0c927e967 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4c0c927e967 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4c0c927e967>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4c0c927e967>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4c0c93426c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4c0c93426c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4c0c93426c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4c0c93426c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d6e20da7dd96 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d6e20da7dd96 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d6e20da7dd96>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d6e20da7dd96>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dab85f2e03b9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dab85f2e03b9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dab85f2e03b9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dab85f2e03b9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dab85f36db15 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dab85f36db15 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dab85f36db15>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dab85f36db15>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dab85f3eacc3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dab85f3eacc3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dab85f3eacc3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dab85f3eacc3>()];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_db548b0b92ee {
    pub vsp_read: u64, // offset=0
    pub vsp_write: u64, // offset=8
    pub collocated_read: u64, // offset=16
    pub collocated_write: u64, // offset=24
    pub ref_read_y: u64, // offset=32
    pub ref_read_crcb: u64, // offset=40
    pub ref_write: u64, // offset=48
    pub ref_write_overlap: u64, // offset=56
    pub orig_read: u64, // offset=64
    pub line_buffer_read: u64, // offset=72
    pub line_buffer_write: u64, // offset=80
    pub total: u64, // offset=88
}
unsafe impl Sync for __anon_rec_db548b0b92ee {}
const _: [(); 96] = [(); core::mem::size_of::<__anon_rec_db548b0b92ee>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_db548b0b92ee>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, vsp_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, vsp_write)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, collocated_read)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, collocated_write)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, ref_read_y)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, ref_read_crcb)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, ref_write)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, ref_write_overlap)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, orig_read)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, line_buffer_read)];
const _: [(); 80] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, line_buffer_write)];
const _: [(); 88] = [(); core::mem::offset_of!(__anon_rec_db548b0b92ee, total)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dc9faf7cb7b8 {
    pub dpb_read: u64, // offset=0
    pub line_buffer_read: u64, // offset=8
    pub line_buffer_write: u64, // offset=16
    pub total: u64, // offset=24
}
unsafe impl Sync for __anon_rec_dc9faf7cb7b8 {}
const _: [(); 32] = [(); core::mem::size_of::<__anon_rec_dc9faf7cb7b8>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_dc9faf7cb7b8>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_dc9faf7cb7b8, dpb_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_dc9faf7cb7b8, line_buffer_read)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_dc9faf7cb7b8, line_buffer_write)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_dc9faf7cb7b8, total)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dec0ab545c04 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dec0ab545c04 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dec0ab545c04>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dec0ab545c04>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dec0ab6970bc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_dec0ab6970bc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_dec0ab6970bc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_dec0ab6970bc>()];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_df9598240dfe {
    pub vsp_read: u64, // offset=0
    pub vsp_write: u64, // offset=8
    pub collocated_read: u64, // offset=16
    pub collocated_write: u64, // offset=24
    pub ref_read_y: u64, // offset=32
    pub ref_read_crcb: u64, // offset=40
    pub ref_write: u64, // offset=48
    pub ref_write_overlap: u64, // offset=56
    pub orig_read: u64, // offset=64
    pub line_buffer_read: u64, // offset=72
    pub line_buffer_write: u64, // offset=80
    pub total: u64, // offset=88
}
unsafe impl Sync for __anon_rec_df9598240dfe {}
const _: [(); 96] = [(); core::mem::size_of::<__anon_rec_df9598240dfe>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_df9598240dfe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, vsp_read)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, vsp_write)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, collocated_read)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, collocated_write)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, ref_read_y)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, ref_read_crcb)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, ref_write)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, ref_write_overlap)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, orig_read)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, line_buffer_read)];
const _: [(); 80] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, line_buffer_write)];
const _: [(); 88] = [(); core::mem::offset_of!(__anon_rec_df9598240dfe, total)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_e3e3a62ce44e {
    pub val_chng: mmrm_res_val_chng,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_e3e3a62ce44e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_e3e3a62ce44e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_e3e3a62ce44e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea60fc2d2ab2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea60fc2d2ab2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea60fc2d2ab2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea60fc2d2ab2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea60fc45a56a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea60fc45a56a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea60fc45a56a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea60fc45a56a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec6116a8f6b5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec6116a8f6b5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec6116a8f6b5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec6116a8f6b5>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_efd75d0e38e4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_efd75d0e38e4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_efd75d0e38e4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_efd75d0e38e4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_efd75d1a7640 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_efd75d1a7640 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_efd75d1a7640>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_efd75d1a7640>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_efd75d1ee1ee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_efd75d1ee1ee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_efd75d1ee1ee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_efd75d1ee1ee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f058924859bc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f058924859bc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f058924859bc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f058924859bc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f05892502b6a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f05892502b6a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f05892502b6a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f05892502b6a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f05892549718 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f05892549718 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f05892549718>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f05892549718>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f058925902c6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f058925902c6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f058925902c6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f058925902c6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f460de61f1d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f460de61f1d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f460de61f1d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f460de61f1d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f460de665d82 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f460de665d82 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f460de665d82>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f460de665d82>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f460de6ac930 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f460de6ac930 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f460de6ac930>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f460de6ac930>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f460de729ade {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f460de729ade {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f460de729ade>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f460de729ade>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f460de77068c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f460de77068c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f460de77068c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f460de77068c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f9d740cb5c3e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f9d740cb5c3e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f9d740cb5c3e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f9d740cb5c3e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f9d740cfc7ec {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f9d740cfc7ec {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f9d740cfc7ec>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f9d740cfc7ec>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa587470e382 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa587470e382 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa587470e382>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa587470e382>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa5874857563 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa5874857563 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa5874857563>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa5874857563>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa5874895e3a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa5874895e3a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa5874895e3a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa5874895e3a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fa5874923596 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fa5874923596 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fa5874923596>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fa5874923596>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union __anon_rec_fd892c0983de {
    pub uval: u32,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_fd892c0983de {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_fd892c0983de>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_fd892c0983de>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fdc0cce19c8d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fdc0cce19c8d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fdc0cce19c8d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fdc0cce19c8d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fdc0cce21f64 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fdc0cce21f64 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fdc0cce21f64>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fdc0cce21f64>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fdc0cce9f112 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fdc0cce9f112 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fdc0cce9f112>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fdc0cce9f112>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fdc0ccf24597 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fdc0ccf24597 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fdc0ccf24597>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fdc0ccf24597>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct addr_range {
    pub start: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for addr_range {}
const _: [(); 8] = [(); core::mem::size_of::<addr_range>()];
const _: [(); 4] = [(); core::mem::align_of::<addr_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(addr_range, start)];
const _: [(); 4] = [(); core::mem::offset_of!(addr_range, size)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=204 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct api_calculation_bw_output {
    pub vsp_read_noc: u32, // offset=0
    pub vsp_write_noc: u32, // offset=4
    pub vsp_read_ddr: u32, // offset=8
    pub vsp_write_ddr: u32, // offset=12
    _pad_0: [u8; 8],
    pub collocated_rd_noc: u32, // offset=24
    pub collocated_wr_noc: u32, // offset=28
    pub collocated_rd_ddr: u32, // offset=32
    pub collocated_wr_ddr: u32, // offset=36
    pub collocated_rd_wr_total_noc: u32, // offset=40
    pub collocated_rd_wr_total_ddr: u32, // offset=44
    pub dpb_rd_y_noc: u32, // offset=48
    pub dpb_rd_crcb_noc: u32, // offset=52
    pub dpb_rdwr_duetooverlap_noc: u32, // offset=56
    pub dpb_wr_noc: u32, // offset=60
    pub dpb_rd_y_ddr: u32, // offset=64
    pub dpb_rd_crcb_ddr: u32, // offset=68
    pub dpb_rdwr_duetooverlap_ddr: u32, // offset=72
    pub dpb_wr_ddr: u32, // offset=76
    _pad_1: [u8; 8],
    pub opb_write_total_noc: u32, // offset=88
    pub opb_write_total_ddr: u32, // offset=92
    pub ipb_rd_total_noc: u32, // offset=96
    pub ipb_rd_total_ddr: u32, // offset=100
    pub bse_tlb_rd_noc: u32, // offset=104
    pub bse_tlb_wr_noc: u32, // offset=108
    pub bse_tlb_rd_ddr: u32, // offset=112
    pub bse_tlb_wr_ddr: u32, // offset=116
    _pad_2: [u8; 8],
    pub statistics_rd_noc: u32, // offset=128
    pub statistics_wr_noc: u32, // offset=132
    pub statistics_rd_ddr: u32, // offset=136
    pub statistics_wr_ddr: u32, // offset=140
    pub mmu_rd_noc: u32, // offset=144
    pub mmu_rd_ddr: u32, // offset=148
    pub noc_bw_rd: u32, // offset=152
    pub noc_bw_wr: u32, // offset=156
    pub ddr_bw_rd: u32, // offset=160
    pub ddr_bw_wr: u32, // offset=164
    _pad_3: [u8; 36],
}
unsafe impl Sync for api_calculation_bw_output {}
const _: [(); 204] = [(); core::mem::size_of::<api_calculation_bw_output>()];
const _: [(); 4] = [(); core::mem::align_of::<api_calculation_bw_output>()];
const _: [(); 0] = [(); core::mem::offset_of!(api_calculation_bw_output, vsp_read_noc)];
const _: [(); 4] = [(); core::mem::offset_of!(api_calculation_bw_output, vsp_write_noc)];
const _: [(); 8] = [(); core::mem::offset_of!(api_calculation_bw_output, vsp_read_ddr)];
const _: [(); 12] = [(); core::mem::offset_of!(api_calculation_bw_output, vsp_write_ddr)];
const _: [(); 24] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_rd_noc)];
const _: [(); 28] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_wr_noc)];
const _: [(); 32] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_rd_ddr)];
const _: [(); 36] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_wr_ddr)];
const _: [(); 40] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_rd_wr_total_noc)];
const _: [(); 44] = [(); core::mem::offset_of!(api_calculation_bw_output, collocated_rd_wr_total_ddr)];
const _: [(); 48] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rd_y_noc)];
const _: [(); 52] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rd_crcb_noc)];
const _: [(); 56] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rdwr_duetooverlap_noc)];
const _: [(); 60] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_wr_noc)];
const _: [(); 64] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rd_y_ddr)];
const _: [(); 68] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rd_crcb_ddr)];
const _: [(); 72] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_rdwr_duetooverlap_ddr)];
const _: [(); 76] = [(); core::mem::offset_of!(api_calculation_bw_output, dpb_wr_ddr)];
const _: [(); 88] = [(); core::mem::offset_of!(api_calculation_bw_output, opb_write_total_noc)];
const _: [(); 92] = [(); core::mem::offset_of!(api_calculation_bw_output, opb_write_total_ddr)];
const _: [(); 96] = [(); core::mem::offset_of!(api_calculation_bw_output, ipb_rd_total_noc)];
const _: [(); 100] = [(); core::mem::offset_of!(api_calculation_bw_output, ipb_rd_total_ddr)];
const _: [(); 104] = [(); core::mem::offset_of!(api_calculation_bw_output, bse_tlb_rd_noc)];
const _: [(); 108] = [(); core::mem::offset_of!(api_calculation_bw_output, bse_tlb_wr_noc)];
const _: [(); 112] = [(); core::mem::offset_of!(api_calculation_bw_output, bse_tlb_rd_ddr)];
const _: [(); 116] = [(); core::mem::offset_of!(api_calculation_bw_output, bse_tlb_wr_ddr)];
const _: [(); 128] = [(); core::mem::offset_of!(api_calculation_bw_output, statistics_rd_noc)];
const _: [(); 132] = [(); core::mem::offset_of!(api_calculation_bw_output, statistics_wr_noc)];
const _: [(); 136] = [(); core::mem::offset_of!(api_calculation_bw_output, statistics_rd_ddr)];
const _: [(); 140] = [(); core::mem::offset_of!(api_calculation_bw_output, statistics_wr_ddr)];
const _: [(); 144] = [(); core::mem::offset_of!(api_calculation_bw_output, mmu_rd_noc)];
const _: [(); 148] = [(); core::mem::offset_of!(api_calculation_bw_output, mmu_rd_ddr)];
const _: [(); 152] = [(); core::mem::offset_of!(api_calculation_bw_output, noc_bw_rd)];
const _: [(); 156] = [(); core::mem::offset_of!(api_calculation_bw_output, noc_bw_wr)];
const _: [(); 160] = [(); core::mem::offset_of!(api_calculation_bw_output, ddr_bw_rd)];
const _: [(); 164] = [(); core::mem::offset_of!(api_calculation_bw_output, ddr_bw_wr)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct api_calculation_freq_output {
    pub vpp_min_freq: u32, // offset=0
    pub vsp_min_freq: u32, // offset=4
    pub tensilica_min_freq: u32, // offset=8
    pub hw_min_freq: u32, // offset=12
    pub enc_hqmode: u32, // offset=16
    _pad_0: [u8; 8],
}
unsafe impl Sync for api_calculation_freq_output {}
const _: [(); 28] = [(); core::mem::size_of::<api_calculation_freq_output>()];
const _: [(); 4] = [(); core::mem::align_of::<api_calculation_freq_output>()];
const _: [(); 0] = [(); core::mem::offset_of!(api_calculation_freq_output, vpp_min_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(api_calculation_freq_output, vsp_min_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(api_calculation_freq_output, tensilica_min_freq)];
const _: [(); 12] = [(); core::mem::offset_of!(api_calculation_freq_output, hw_min_freq)];
const _: [(); 16] = [(); core::mem::offset_of!(api_calculation_freq_output, enc_hqmode)];

// kernel-abi | clang sizeof=124 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct api_calculation_input {
    pub decoder_or_encoder: u32, // offset=0
    pub chipset_gen: u32, // offset=4
    pub codec: u32, // offset=8
    pub lcu_size: u32, // offset=12
    pub pipe_num: u32, // offset=16
    pub frame_rate: u32, // offset=20
    pub frame_width: u32, // offset=24
    pub frame_height: u32, // offset=28
    pub vsp_vpp_mode: u32, // offset=32
    pub entropy_coding_mode: u32, // offset=36
    pub hierachical_layer: u32, // offset=40
    pub complexity_setting: u32, // offset=44
    pub status_llc_onoff: u32, // offset=48
    pub bitdepth: u32, // offset=52
    pub linear_opb: u32, // offset=56
    pub split_opb: u32, // offset=60
    pub linear_ipb: u32, // offset=64
    pub lossy_ipb: u32, // offset=68
    pub ipb_yuvrgb: u32, // offset=72
    pub encoder_multiref: u32, // offset=76
    pub bitrate_mbps: u32, // offset=80
    pub refframe_complexity: u32, // offset=84
    pub cr_ipb: u32, // offset=88
    pub cr_rpb: u32, // offset=92
    pub cr_dpb: u32, // offset=96
    pub cr_opb: u32, // offset=100
    pub av1d_commer_tile_enable: u32, // offset=104
    pub regression_mode: u32, // offset=108
    pub lumaonly_decode: u32, // offset=112
    pub format_10bpp: u32, // offset=116
    pub vpu_ver: u32, // offset=120
}
unsafe impl Sync for api_calculation_input {}
const _: [(); 124] = [(); core::mem::size_of::<api_calculation_input>()];
const _: [(); 4] = [(); core::mem::align_of::<api_calculation_input>()];
const _: [(); 0] = [(); core::mem::offset_of!(api_calculation_input, decoder_or_encoder)];
const _: [(); 4] = [(); core::mem::offset_of!(api_calculation_input, chipset_gen)];
const _: [(); 8] = [(); core::mem::offset_of!(api_calculation_input, codec)];
const _: [(); 12] = [(); core::mem::offset_of!(api_calculation_input, lcu_size)];
const _: [(); 16] = [(); core::mem::offset_of!(api_calculation_input, pipe_num)];
const _: [(); 20] = [(); core::mem::offset_of!(api_calculation_input, frame_rate)];
const _: [(); 24] = [(); core::mem::offset_of!(api_calculation_input, frame_width)];
const _: [(); 28] = [(); core::mem::offset_of!(api_calculation_input, frame_height)];
const _: [(); 32] = [(); core::mem::offset_of!(api_calculation_input, vsp_vpp_mode)];
const _: [(); 36] = [(); core::mem::offset_of!(api_calculation_input, entropy_coding_mode)];
const _: [(); 40] = [(); core::mem::offset_of!(api_calculation_input, hierachical_layer)];
const _: [(); 44] = [(); core::mem::offset_of!(api_calculation_input, complexity_setting)];
const _: [(); 48] = [(); core::mem::offset_of!(api_calculation_input, status_llc_onoff)];
const _: [(); 52] = [(); core::mem::offset_of!(api_calculation_input, bitdepth)];
const _: [(); 56] = [(); core::mem::offset_of!(api_calculation_input, linear_opb)];
const _: [(); 60] = [(); core::mem::offset_of!(api_calculation_input, split_opb)];
const _: [(); 64] = [(); core::mem::offset_of!(api_calculation_input, linear_ipb)];
const _: [(); 68] = [(); core::mem::offset_of!(api_calculation_input, lossy_ipb)];
const _: [(); 72] = [(); core::mem::offset_of!(api_calculation_input, ipb_yuvrgb)];
const _: [(); 76] = [(); core::mem::offset_of!(api_calculation_input, encoder_multiref)];
const _: [(); 80] = [(); core::mem::offset_of!(api_calculation_input, bitrate_mbps)];
const _: [(); 84] = [(); core::mem::offset_of!(api_calculation_input, refframe_complexity)];
const _: [(); 88] = [(); core::mem::offset_of!(api_calculation_input, cr_ipb)];
const _: [(); 92] = [(); core::mem::offset_of!(api_calculation_input, cr_rpb)];
const _: [(); 96] = [(); core::mem::offset_of!(api_calculation_input, cr_dpb)];
const _: [(); 100] = [(); core::mem::offset_of!(api_calculation_input, cr_opb)];
const _: [(); 104] = [(); core::mem::offset_of!(api_calculation_input, av1d_commer_tile_enable)];
const _: [(); 108] = [(); core::mem::offset_of!(api_calculation_input, regression_mode)];
const _: [(); 112] = [(); core::mem::offset_of!(api_calculation_input, lumaonly_decode)];
const _: [(); 116] = [(); core::mem::offset_of!(api_calculation_input, format_10bpp)];
const _: [(); 120] = [(); core::mem::offset_of!(api_calculation_input, vpu_ver)];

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

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut attribute, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];
const _: [(); 32] = [(); core::mem::offset_of!(attribute_group, attrs)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct buf_queue {
    pub vb2q: *mut vb2_queue, // offset=0
}
unsafe impl Sync for buf_queue {}
const _: [(); 8] = [(); core::mem::size_of::<buf_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<buf_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(buf_queue, vb2q)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_info {
    pub icc: *mut icc_path, // offset=0
    pub name: *const u8, // offset=8
    pub min_kbps: u32, // offset=16
    pub max_kbps: u32, // offset=20
}
unsafe impl Sync for bus_info {}
const _: [(); 24] = [(); core::mem::size_of::<bus_info>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_info, icc)];
const _: [(); 8] = [(); core::mem::offset_of!(bus_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(bus_info, min_kbps)];
const _: [(); 20] = [(); core::mem::offset_of!(bus_info, max_kbps)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bw_table {
    pub name: *const u8, // offset=0
    pub min_kbps: u32, // offset=8
    pub max_kbps: u32, // offset=12
}
unsafe impl Sync for bw_table {}
const _: [(); 16] = [(); core::mem::size_of::<bw_table>()];
const _: [(); 8] = [(); core::mem::align_of::<bw_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(bw_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(bw_table, min_kbps)];
const _: [(); 12] = [(); core::mem::offset_of!(bw_table, max_kbps)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_rst_table {
    pub name: *const u8, // offset=0
    pub exclusive_release: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for clk_rst_table {}
const _: [(); 16] = [(); core::mem::size_of::<clk_rst_table>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_rst_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_rst_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_rst_table, exclusive_release)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_table {
    pub name: *const u8, // offset=0
    pub clk_id: u32, // offset=8
    pub scaling: bool, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for clk_table {}
const _: [(); 16] = [(); core::mem::size_of::<clk_table>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_table, clk_id)];
const _: [(); 12] = [(); core::mem::offset_of!(clk_table, scaling)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_info {
    pub clk: *mut clk, // offset=0
    pub name: *const u8, // offset=8
    pub clk_id: u32, // offset=16
    pub has_scaling: bool, // offset=20
    _pad_0: [u8; 3],
    pub prev: u64, // offset=24
    pub mmrm_client: *mut mmrm_client, // offset=32
    pub residency_list: list_head, // offset=40
}
unsafe impl Sync for clock_info {}
const _: [(); 56] = [(); core::mem::size_of::<clock_info>()];
const _: [(); 8] = [(); core::mem::align_of::<clock_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_info, clk)];
const _: [(); 8] = [(); core::mem::offset_of!(clock_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(clock_info, clk_id)];
const _: [(); 20] = [(); core::mem::offset_of!(clock_info, has_scaling)];
const _: [(); 24] = [(); core::mem::offset_of!(clock_info, prev)];
const _: [(); 32] = [(); core::mem::offset_of!(clock_info, mmrm_client)];
const _: [(); 40] = [(); core::mem::offset_of!(clock_info, residency_list)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_residency {
    pub list: list_head, // offset=0
    pub rate: u64, // offset=16
    pub start_time_us: u64, // offset=24
    pub total_time_us: u64, // offset=32
}
unsafe impl Sync for clock_residency {}
const _: [(); 40] = [(); core::mem::size_of::<clock_residency>()];
const _: [(); 8] = [(); core::mem::align_of::<clock_residency>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_residency, list)];
const _: [(); 16] = [(); core::mem::offset_of!(clock_residency, rate)];
const _: [(); 24] = [(); core::mem::offset_of!(clock_residency, start_time_us)];
const _: [(); 32] = [(); core::mem::offset_of!(clock_residency, total_time_us)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct codec_info {
    pub v4l2_codec: u32, // offset=0
    pub vidc_codec: u32, // offset=4
    pub pixfmt_name: *const u8, // offset=8
}
unsafe impl Sync for codec_info {}
const _: [(); 16] = [(); core::mem::size_of::<codec_info>()];
const _: [(); 8] = [(); core::mem::align_of::<codec_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(codec_info, v4l2_codec)];
const _: [(); 4] = [(); core::mem::offset_of!(codec_info, vidc_codec)];
const _: [(); 8] = [(); core::mem::offset_of!(codec_info, pixfmt_name)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct color_format_info {
    pub v4l2_color_format: u32, // offset=0
    pub vidc_color_format: u32, // offset=4
    pub pixfmt_name: *const u8, // offset=8
}
unsafe impl Sync for color_format_info {}
const _: [(); 16] = [(); core::mem::size_of::<color_format_info>()];
const _: [(); 8] = [(); core::mem::align_of::<color_format_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(color_format_info, v4l2_color_format)];
const _: [(); 4] = [(); core::mem::offset_of!(color_format_info, vidc_color_format)];
const _: [(); 8] = [(); core::mem::offset_of!(color_format_info, pixfmt_name)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct color_primaries_info {
    pub v4l2_color_primaries: u32, // offset=0
    pub vidc_color_primaries: u32, // offset=4
}
unsafe impl Sync for color_primaries_info {}
const _: [(); 8] = [(); core::mem::size_of::<color_primaries_info>()];
const _: [(); 4] = [(); core::mem::align_of::<color_primaries_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(color_primaries_info, v4l2_color_primaries)];
const _: [(); 4] = [(); core::mem::offset_of!(color_primaries_info, vidc_color_primaries)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_master_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device)>, // offset=8
}
unsafe impl Sync for component_master_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_master_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_master_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_master_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_master_ops, unbind)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_match { _opaque: [u8; 0] }
unsafe impl Sync for component_match {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for component_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_ops, unbind)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct compression_factors {
    pub dpb_cf_y: u32, // offset=0
    pub dpb_cf_cbcr: u32, // offset=4
    pub opb_cf_ycbcr: u32, // offset=8
    pub dpb_cr_y: u32, // offset=12
    pub ipb_cr_y: u32, // offset=16
    pub ipb_cr: u32, // offset=20
}
unsafe impl Sync for compression_factors {}
const _: [(); 24] = [(); core::mem::size_of::<compression_factors>()];
const _: [(); 4] = [(); core::mem::align_of::<compression_factors>()];
const _: [(); 0] = [(); core::mem::offset_of!(compression_factors, dpb_cf_y)];
const _: [(); 4] = [(); core::mem::offset_of!(compression_factors, dpb_cf_cbcr)];
const _: [(); 8] = [(); core::mem::offset_of!(compression_factors, opb_cf_ycbcr)];
const _: [(); 12] = [(); core::mem::offset_of!(compression_factors, dpb_cr_y)];
const _: [(); 16] = [(); core::mem::offset_of!(compression_factors, ipb_cr_y)];
const _: [(); 20] = [(); core::mem::offset_of!(compression_factors, ipb_cr)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct context_bank_info {
    pub name: *const u8, // offset=0
    pub addr_range: addr_range, // offset=8
    pub secure: bool, // offset=16
    pub dma_coherant: bool, // offset=17
    _pad_0: [u8; 6],
    pub dev: *mut device, // offset=24
    pub domain: *mut iommu_domain, // offset=32
    pub region: u32, // offset=40
    _pad_1: [u8; 4],
    pub dma_mask: u64, // offset=48
}
unsafe impl Sync for context_bank_info {}
const _: [(); 56] = [(); core::mem::size_of::<context_bank_info>()];
const _: [(); 8] = [(); core::mem::align_of::<context_bank_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(context_bank_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(context_bank_info, addr_range)];
const _: [(); 16] = [(); core::mem::offset_of!(context_bank_info, secure)];
const _: [(); 17] = [(); core::mem::offset_of!(context_bank_info, dma_coherant)];
const _: [(); 24] = [(); core::mem::offset_of!(context_bank_info, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(context_bank_info, domain)];
const _: [(); 40] = [(); core::mem::offset_of!(context_bank_info, region)];
const _: [(); 48] = [(); core::mem::offset_of!(context_bank_info, dma_mask)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct context_bank_table {
    pub name: *const u8, // offset=0
    pub start: u32, // offset=8
    pub size: u32, // offset=12
    pub secure: bool, // offset=16
    pub dma_coherant: bool, // offset=17
    _pad_0: [u8; 2],
    pub region: u32, // offset=20
    pub dma_mask: u64, // offset=24
}
unsafe impl Sync for context_bank_table {}
const _: [(); 32] = [(); core::mem::size_of::<context_bank_table>()];
const _: [(); 8] = [(); core::mem::align_of::<context_bank_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(context_bank_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(context_bank_table, start)];
const _: [(); 12] = [(); core::mem::offset_of!(context_bank_table, size)];
const _: [(); 16] = [(); core::mem::offset_of!(context_bank_table, secure)];
const _: [(); 17] = [(); core::mem::offset_of!(context_bank_table, dma_coherant)];
const _: [(); 20] = [(); core::mem::offset_of!(context_bank_table, region)];
const _: [(); 24] = [(); core::mem::offset_of!(context_bank_table, dma_mask)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct core_inst_pair {
    pub core: *mut msm_vidc_core, // offset=0
    pub inst: *mut msm_vidc_inst, // offset=8
}
unsafe impl Sync for core_inst_pair {}
const _: [(); 16] = [(); core::mem::size_of::<core_inst_pair>()];
const _: [(); 8] = [(); core::mem::align_of::<core_inst_pair>()];
const _: [(); 0] = [(); core::mem::offset_of!(core_inst_pair, core)];
const _: [(); 8] = [(); core::mem::offset_of!(core_inst_pair, inst)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct debug_buf_count {
    pub etb: u64, // offset=0
    pub ftb: u64, // offset=8
    pub fbd: u64, // offset=16
    pub ebd: u64, // offset=24
}
unsafe impl Sync for debug_buf_count {}
const _: [(); 32] = [(); core::mem::size_of::<debug_buf_count>()];
const _: [(); 8] = [(); core::mem::align_of::<debug_buf_count>()];
const _: [(); 0] = [(); core::mem::offset_of!(debug_buf_count, etb)];
const _: [(); 8] = [(); core::mem::offset_of!(debug_buf_count, ftb)];
const _: [(); 16] = [(); core::mem::offset_of!(debug_buf_count, fbd)];
const _: [(); 24] = [(); core::mem::offset_of!(debug_buf_count, ebd)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 48],
    pub d_inode: *mut inode, // offset=48
    _pad_1: [u8; 136],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];
const _: [(); 48] = [(); core::mem::offset_of!(dentry, d_inode)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_domain_attach_data {
    pub pd_names: *const *const u8, // offset=0
    pub num_pd_names: u32, // offset=8
    pub pd_flags: u32, // offset=12
}
unsafe impl Sync for dev_pm_domain_attach_data {}
const _: [(); 16] = [(); core::mem::size_of::<dev_pm_domain_attach_data>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_domain_attach_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_pm_domain_attach_data, pd_names)];
const _: [(); 8] = [(); core::mem::offset_of!(dev_pm_domain_attach_data, num_pd_names)];
const _: [(); 12] = [(); core::mem::offset_of!(dev_pm_domain_attach_data, pd_flags)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_domain_list {
    pub pd_devs: *mut *mut device, // offset=0
    _pad_0: [u8; 24],
}
unsafe impl Sync for dev_pm_domain_list {}
const _: [(); 32] = [(); core::mem::size_of::<dev_pm_domain_list>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_domain_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_pm_domain_list, pd_devs)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_opp { _opaque: [u8; 0] }
unsafe impl Sync for dev_pm_opp {}

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 120],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 32],
    pub driver: *mut device_driver, // offset=104
    _pad_1: [u8; 528],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_2: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_3: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 104] = [(); core::mem::offset_of!(device, driver)];
const _: [(); 640] = [(); core::mem::offset_of!(device, dma_parms)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(device_attribute, store)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_dma_parameters {
    _pad_0: [u8; 16],
}
unsafe impl Sync for device_dma_parameters {}
const _: [(); 16] = [(); core::mem::size_of::<device_dma_parameters>()];
const _: [(); 8] = [(); core::mem::align_of::<device_dma_parameters>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 28],
    pub probe_type: u32, // offset=36
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 36] = [(); core::mem::offset_of!(device_driver, probe_type)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_link {
    _pad_0: [u8; 48],
    pub link_dev: device, // offset=48
    _pad_1: [u8; 56],
}
unsafe impl Sync for device_link {}
const _: [(); 928] = [(); core::mem::size_of::<device_link>()];
const _: [(); 8] = [(); core::mem::align_of::<device_link>()];
const _: [(); 48] = [(); core::mem::offset_of!(device_link, link_dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_region_info {
    pub name: *const u8, // offset=0
    pub phy_addr: u64, // offset=8
    pub size: u32, // offset=16
    pub dev_addr: u32, // offset=20
    pub region: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for device_region_info {}
const _: [(); 32] = [(); core::mem::size_of::<device_region_info>()];
const _: [(); 8] = [(); core::mem::align_of::<device_region_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_region_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(device_region_info, phy_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_region_info, size)];
const _: [(); 20] = [(); core::mem::offset_of!(device_region_info, dev_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(device_region_info, region)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_region_table {
    pub name: *const u8, // offset=0
    pub phy_addr: u64, // offset=8
    pub size: u32, // offset=16
    pub dev_addr: u32, // offset=20
    pub region: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for device_region_table {}
const _: [(); 32] = [(); core::mem::size_of::<device_region_table>()];
const _: [(); 8] = [(); core::mem::align_of::<device_region_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_region_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(device_region_table, phy_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_region_table, size)];
const _: [(); 20] = [(); core::mem::offset_of!(device_region_table, dev_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(device_region_table, region)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 8],
    pub file: *mut file, // offset=8
    _pad_1: [u8; 216],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf, file)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 64],
    pub dma_map_attrs: u64, // offset=64
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];
const _: [(); 64] = [(); core::mem::offset_of!(dma_buf_attachment, dma_map_attrs)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence {
    _pad_0: [u8; 40],
    pub seqno: u64, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence, seqno)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_ops {
    pub get_driver_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=0
    pub get_timeline_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=8
    _pad_0: [u8; 24],
    pub release: Option<unsafe extern "C" fn(*mut dma_fence)>, // offset=40
    _pad_1: [u8; 8],
}
unsafe impl Sync for dma_fence_ops {}
const _: [(); 56] = [(); core::mem::size_of::<dma_fence_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_ops, get_driver_name)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_fence_ops, get_timeline_name)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence_ops, release)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_heap { _opaque: [u8; 0] }
unsafe impl Sync for dma_heap {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dump {
    pub key: *mut u8, // offset=0
    pub format: *mut u8, // offset=8
    pub val: u64, // offset=16
}
unsafe impl Sync for dump {}
const _: [(); 24] = [(); core::mem::size_of::<dump>()];
const _: [(); 8] = [(); core::mem::align_of::<dump>()];
const _: [(); 0] = [(); core::mem::offset_of!(dump, key)];
const _: [(); 8] = [(); core::mem::offset_of!(dump, format)];
const _: [(); 16] = [(); core::mem::offset_of!(dump, val)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 24],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 136],
    pub f_ref: file_ref_t, // offset=168
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 168] = [(); core::mem::offset_of!(file, f_ref)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 64],
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 152],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file_ref_t {
    _pad_0: [u8; 8],
}
unsafe impl Sync for file_ref_t {}
const _: [(); 8] = [(); core::mem::size_of::<file_ref_t>()];
const _: [(); 8] = [(); core::mem::align_of::<file_ref_t>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct firmware {
    _pad_0: [u8; 24],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct freq_table {
    pub freq: u64, // offset=0
}
unsafe impl Sync for freq_table {}
const _: [(); 8] = [(); core::mem::size_of::<freq_table>()];
const _: [(); 8] = [(); core::mem::align_of::<freq_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(freq_table, freq)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct frequency_table {
    pub freq: u64, // offset=0
}
unsafe impl Sync for frequency_table {}
const _: [(); 8] = [(); core::mem::size_of::<frequency_table>()];
const _: [(); 8] = [(); core::mem::align_of::<frequency_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(frequency_table, freq)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct h264_level_table {
    pub level: u64, // offset=0
    pub max_mbsps: u64, // offset=8
    pub max_frame_size: u64, // offset=16
    pub max_bit_rate: u64, // offset=24
    pub max_dpb_mbs: u64, // offset=32
}
unsafe impl Sync for h264_level_table {}
const _: [(); 40] = [(); core::mem::size_of::<h264_level_table>()];
const _: [(); 8] = [(); core::mem::align_of::<h264_level_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(h264_level_table, level)];
const _: [(); 8] = [(); core::mem::offset_of!(h264_level_table, max_mbsps)];
const _: [(); 16] = [(); core::mem::offset_of!(h264_level_table, max_frame_size)];
const _: [(); 24] = [(); core::mem::offset_of!(h264_level_table, max_bit_rate)];
const _: [(); 32] = [(); core::mem::offset_of!(h264_level_table, max_dpb_mbs)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct h265_level_table {
    pub level: u64, // offset=0
    pub max_mbsps: u64, // offset=8
    pub max_frame_size: u64, // offset=16
    pub max_br_main_tier: u64, // offset=24
    pub max_br_high_tier: u64, // offset=32
}
unsafe impl Sync for h265_level_table {}
const _: [(); 40] = [(); core::mem::size_of::<h265_level_table>()];
const _: [(); 8] = [(); core::mem::align_of::<h265_level_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(h265_level_table, level)];
const _: [(); 8] = [(); core::mem::offset_of!(h265_level_table, max_mbsps)];
const _: [(); 16] = [(); core::mem::offset_of!(h265_level_table, max_frame_size)];
const _: [(); 24] = [(); core::mem::offset_of!(h265_level_table, max_br_main_tier)];
const _: [(); 32] = [(); core::mem::offset_of!(h265_level_table, max_br_high_tier)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_buffer {
    pub r#type: u32, // offset=0
    pub index: u32, // offset=4
    pub base_address: u64, // offset=8
    pub addr_offset: u32, // offset=16
    pub buffer_size: u32, // offset=20
    pub data_offset: u32, // offset=24
    pub data_size: u32, // offset=28
    pub timestamp: u64, // offset=32
    pub flags: u32, // offset=40
    _pad_0: [u8; 20],
}
unsafe impl Sync for hfi_buffer {}
const _: [(); 64] = [(); core::mem::size_of::<hfi_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<hfi_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_buffer, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_buffer, index)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_buffer, base_address)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_buffer, addr_offset)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_buffer, buffer_size)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_buffer, data_offset)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_buffer, data_size)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_buffer, timestamp)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_buffer, flags)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_debug_header {
    pub size: u32, // offset=0
    _pad_0: [u8; 12],
}
unsafe impl Sync for hfi_debug_header {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_debug_header>()];
const _: [(); 4] = [(); core::mem::align_of::<hfi_debug_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_debug_header, size)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_header {
    pub size: u32, // offset=0
    pub session_id: u32, // offset=4
    pub header_id: u32, // offset=8
    _pad_0: [u8; 16],
    pub num_packets: u32, // offset=28
}
unsafe impl Sync for hfi_header {}
const _: [(); 32] = [(); core::mem::size_of::<hfi_header>()];
const _: [(); 4] = [(); core::mem::align_of::<hfi_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_header, size)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_header, session_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_header, header_id)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_header, num_packets)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_packet {
    pub size: u32, // offset=0
    pub r#type: u32, // offset=4
    pub flags: u32, // offset=8
    pub payload_info: u32, // offset=12
    pub port: u32, // offset=16
    pub packet_id: u32, // offset=20
    _pad_0: [u8; 8],
}
unsafe impl Sync for hfi_packet {}
const _: [(); 32] = [(); core::mem::size_of::<hfi_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<hfi_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_packet, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_packet, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_packet, payload_info)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_packet, port)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_packet, packet_id)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_pending_packet {
    pub list: list_head, // offset=0
    pub data: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for hfi_pending_packet {}
const _: [(); 24] = [(); core::mem::size_of::<hfi_pending_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<hfi_pending_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_pending_packet, list)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_pending_packet, data)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_queue_header {
    pub qhdr_status: u32, // offset=0
    pub qhdr_start_addr: u32, // offset=4
    pub qhdr_type: u32, // offset=8
    pub qhdr_q_size: u32, // offset=12
    pub qhdr_pkt_size: u32, // offset=16
    _pad_0: [u8; 4],
    pub qhdr_rx_wm: u32, // offset=24
    pub qhdr_tx_wm: u32, // offset=28
    pub qhdr_rx_req: u32, // offset=32
    pub qhdr_tx_req: u32, // offset=36
    pub qhdr_rx_irq_status: u32, // offset=40
    pub qhdr_tx_irq_status: u32, // offset=44
    pub qhdr_read_idx: u32, // offset=48
    pub qhdr_write_idx: u32, // offset=52
}
unsafe impl Sync for hfi_queue_header {}
const _: [(); 56] = [(); core::mem::size_of::<hfi_queue_header>()];
const _: [(); 4] = [(); core::mem::align_of::<hfi_queue_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_status)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_start_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_type)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_q_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_pkt_size)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_rx_wm)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_tx_wm)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_rx_req)];
const _: [(); 36] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_tx_req)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_rx_irq_status)];
const _: [(); 44] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_tx_irq_status)];
const _: [(); 48] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_read_idx)];
const _: [(); 52] = [(); core::mem::offset_of!(hfi_queue_header, qhdr_write_idx)];

// kernel-abi | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_queue_table_header {
    pub qtbl_version: u32, // offset=0
    pub qtbl_size: u32, // offset=4
    pub qtbl_qhdr0_offset: u32, // offset=8
    pub qtbl_qhdr_size: u32, // offset=12
    pub qtbl_num_q: u32, // offset=16
    pub qtbl_num_active_q: u32, // offset=20
    pub device_addr: *mut core::ffi::c_void, // offset=24
    pub name: [u8; 256], // offset=32
}
unsafe impl Sync for hfi_queue_table_header {}
const _: [(); 288] = [(); core::mem::size_of::<hfi_queue_table_header>()];
const _: [(); 8] = [(); core::mem::align_of::<hfi_queue_table_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_version)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_size)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_qhdr0_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_qhdr_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_num_q)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_queue_table_header, qtbl_num_active_q)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_queue_table_header, device_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_queue_table_header, name)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 64],
    pub i_ino: u64, // offset=64
    _pad_1: [u8; 480],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 64] = [(); core::mem::offset_of!(inode, i_ino)];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 4],
    pub cookie_type: u32, // offset=4
    _pad_1: [u8; 104],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];
const _: [(); 4] = [(); core::mem::offset_of!(iommu_domain, cookie_type)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iosys_map {
    pub vaddr: *mut core::ffi::c_void, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for iosys_map {}
const _: [(); 16] = [(); core::mem::size_of::<iosys_map>()];
const _: [(); 8] = [(); core::mem::align_of::<iosys_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(iosys_map, vaddr)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param {
    pub name: *const u8, // offset=0
    pub r#mod: *mut module, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub perm: u16, // offset=24
    pub level: i8, // offset=26
    pub flags: u8, // offset=27
    _pad_0: [u8; 4],
    pub arg: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for kernel_param {}
const _: [(); 40] = [(); core::mem::size_of::<kernel_param>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_param, name)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param, r#mod)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kernel_param, perm)];
const _: [(); 26] = [(); core::mem::offset_of!(kernel_param, level)];
const _: [(); 27] = [(); core::mem::offset_of!(kernel_param, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arg)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 8],
    pub set: Option<unsafe extern "C" fn(*const u8, *const kernel_param) -> i32>, // offset=8
    pub get: Option<unsafe extern "C" fn(*mut u8, *const kernel_param) -> i32>, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param_ops, set)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param_ops, get)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kobject {
    _pad_0: [u8; 64],
}
unsafe impl Sync for kobject {}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct llcc_slice_desc {
    pub slice_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub slice_size: u64, // offset=8
    _pad_1: [u8; 8],
}
unsafe impl Sync for llcc_slice_desc {}
const _: [(); 24] = [(); core::mem::size_of::<llcc_slice_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<llcc_slice_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(llcc_slice_desc, slice_id)];
const _: [(); 8] = [(); core::mem::offset_of!(llcc_slice_desc, slice_size)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lut {
    pub frame_size: i32, // offset=0
    pub frame_rate: i32, // offset=4
    pub bitrate: u64, // offset=8
    pub compression_ratio: [__anon_rec_88c995b27854; 5], // offset=16
}
unsafe impl Sync for lut {}
const _: [(); 96] = [(); core::mem::size_of::<lut>()];
const _: [(); 8] = [(); core::mem::align_of::<lut>()];
const _: [(); 0] = [(); core::mem::offset_of!(lut, frame_size)];
const _: [(); 4] = [(); core::mem::offset_of!(lut, frame_rate)];
const _: [(); 8] = [(); core::mem::offset_of!(lut, bitrate)];
const _: [(); 16] = [(); core::mem::offset_of!(lut, compression_ratio)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct matrix_coeff_info {
    pub v4l2_matrix_coeff: u32, // offset=0
    pub vidc_matrix_coeff: u32, // offset=4
}
unsafe impl Sync for matrix_coeff_info {}
const _: [(); 8] = [(); core::mem::size_of::<matrix_coeff_info>()];
const _: [(); 4] = [(); core::mem::align_of::<matrix_coeff_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(matrix_coeff_info, v4l2_matrix_coeff)];
const _: [(); 4] = [(); core::mem::offset_of!(matrix_coeff_info, vidc_matrix_coeff)];

// kernel-abi | clang sizeof=664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct media_device {
    pub dev: *mut device, // offset=0
    _pad_0: [u8; 8],
    pub model: [u8; 32], // offset=16
    _pad_1: [u8; 560],
    pub ops: *const media_device_ops, // offset=608
    _pad_2: [u8; 48],
}
unsafe impl Sync for media_device {}
const _: [(); 664] = [(); core::mem::size_of::<media_device>()];
const _: [(); 8] = [(); core::mem::align_of::<media_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(media_device, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(media_device, model)];
const _: [(); 608] = [(); core::mem::offset_of!(media_device, ops)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct media_device_ops {
    _pad_0: [u8; 24],
    pub req_validate: Option<unsafe extern "C" fn(*mut media_request) -> i32>, // offset=24
    pub req_queue: Option<unsafe extern "C" fn(*mut media_request)>, // offset=32
}
unsafe impl Sync for media_device_ops {}
const _: [(); 40] = [(); core::mem::size_of::<media_device_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<media_device_ops>()];
const _: [(); 24] = [(); core::mem::offset_of!(media_device_ops, req_validate)];
const _: [(); 32] = [(); core::mem::offset_of!(media_device_ops, req_queue)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct media_request {
    _pad_0: [u8; 112],
}
unsafe impl Sync for media_request {}
const _: [(); 112] = [(); core::mem::size_of::<media_request>()];
const _: [(); 8] = [(); core::mem::align_of::<media_request>()];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct media_request_object {
    _pad_0: [u8; 24],
    pub req: *mut media_request, // offset=24
    _pad_1: [u8; 24],
}
unsafe impl Sync for media_request_object {}
const _: [(); 56] = [(); core::mem::size_of::<media_request_object>()];
const _: [(); 8] = [(); core::mem::align_of::<media_request_object>()];
const _: [(); 24] = [(); core::mem::offset_of!(media_request_object, req)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mem_buf_lend_kernel_arg {
    pub nr_acl_entries: u32, // offset=0
    _pad_0: [u8; 4],
    pub vmids: *mut i32, // offset=8
    pub perms: *mut i32, // offset=16
    _pad_1: [u8; 16],
}
unsafe impl Sync for mem_buf_lend_kernel_arg {}
const _: [(); 40] = [(); core::mem::size_of::<mem_buf_lend_kernel_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<mem_buf_lend_kernel_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, nr_acl_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, vmids)];
const _: [(); 16] = [(); core::mem::offset_of!(mem_buf_lend_kernel_arg, perms)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct mmrm_client {
    _pad_0: [u8; 8],
}
unsafe impl Sync for mmrm_client {}
const _: [(); 8] = [(); core::mem::size_of::<mmrm_client>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client>()];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_data {
    pub num_hw_blocks: u32, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for mmrm_client_data {}
const _: [(); 20] = [(); core::mem::size_of::<mmrm_client_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_data, num_hw_blocks)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_desc {
    pub client_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub client_info: __anon_rec_0c2c70f6aada, // offset=8
    pub priority: u32, // offset=160
    _pad_1: [u8; 4],
    pub pvt_data: *mut core::ffi::c_void, // offset=168
    pub notifier_callback_fn: Option<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>, // offset=176
}
unsafe impl Sync for mmrm_client_desc {}
const _: [(); 184] = [(); core::mem::size_of::<mmrm_client_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_desc, client_type)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_desc, client_info)];
const _: [(); 160] = [(); core::mem::offset_of!(mmrm_client_desc, priority)];
const _: [(); 168] = [(); core::mem::offset_of!(mmrm_client_desc, pvt_data)];
const _: [(); 176] = [(); core::mem::offset_of!(mmrm_client_desc, notifier_callback_fn)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_notifier_data {
    pub cb_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub cb_data: __anon_rec_e3e3a62ce44e, // offset=8
    pub pvt_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for mmrm_client_notifier_data {}
const _: [(); 32] = [(); core::mem::size_of::<mmrm_client_notifier_data>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_notifier_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_notifier_data, cb_type)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_notifier_data, cb_data)];
const _: [(); 24] = [(); core::mem::offset_of!(mmrm_client_notifier_data, pvt_data)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_clk_client_desc {
    pub client_domain: u32, // offset=0
    pub client_id: u32, // offset=4
    pub name: [u8; 128], // offset=8
    pub clk: *mut clk, // offset=136
    _pad_0: [u8; 8],
}
unsafe impl Sync for mmrm_clk_client_desc {}
const _: [(); 152] = [(); core::mem::size_of::<mmrm_clk_client_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_clk_client_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_clk_client_desc, client_domain)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_clk_client_desc, client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_clk_client_desc, name)];
const _: [(); 136] = [(); core::mem::offset_of!(mmrm_clk_client_desc, clk)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_res_val_chng {
    pub old_val: u64, // offset=0
    pub new_val: u64, // offset=8
}
unsafe impl Sync for mmrm_res_val_chng {}
const _: [(); 16] = [(); core::mem::size_of::<mmrm_res_val_chng>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_res_val_chng>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_res_val_chng, old_val)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_res_val_chng, new_val)];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_memory_alloc_header {
    pub list: list_head, // offset=0
    pub r#type: u32, // offset=16
    pub busy: bool, // offset=20
    _pad_0: [u8; 3],
    pub buf: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for msm_memory_alloc_header {}
const _: [(); 32] = [(); core::mem::size_of::<msm_memory_alloc_header>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_memory_alloc_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_memory_alloc_header, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_memory_alloc_header, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_memory_alloc_header, busy)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_memory_alloc_header, buf)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_memory_dmabuf {
    pub list: list_head, // offset=0
    pub dmabuf: *mut dma_buf, // offset=16
    pub refcount: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_memory_dmabuf {}
const _: [(); 32] = [(); core::mem::size_of::<msm_memory_dmabuf>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_memory_dmabuf>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_memory_dmabuf, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_memory_dmabuf, dmabuf)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_memory_dmabuf, refcount)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_memory_pool {
    pub size: u32, // offset=0
    _pad_0: [u8; 4],
    pub name: *mut u8, // offset=8
    pub free_pool: list_head, // offset=16
    pub busy_pool: list_head, // offset=32
}
unsafe impl Sync for msm_memory_pool {}
const _: [(); 48] = [(); core::mem::size_of::<msm_memory_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_memory_pool>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_memory_pool, size)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_memory_pool, name)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_memory_pool, free_pool)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_memory_pool, busy_pool)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_platform_core_capability {
    pub r#type: u32, // offset=0
    pub value: u32, // offset=4
}
unsafe impl Sync for msm_platform_core_capability {}
const _: [(); 8] = [(); core::mem::size_of::<msm_platform_core_capability>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_platform_core_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_platform_core_capability, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_platform_core_capability, value)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_platform_inst_cap_dependency {
    pub cap_id: u32, // offset=0
    pub domain: u32, // offset=4
    pub codec: u32, // offset=8
    pub children: [u32; 25], // offset=12
    pub adjust: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut v4l2_ctrl) -> i32>, // offset=112
    pub set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=120
}
unsafe impl Sync for msm_platform_inst_cap_dependency {}
const _: [(); 128] = [(); core::mem::size_of::<msm_platform_inst_cap_dependency>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_platform_inst_cap_dependency>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, cap_id)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, domain)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, codec)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, children)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, adjust)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_platform_inst_cap_dependency, set)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_platform_inst_capability {
    pub cap_id: u32, // offset=0
    pub domain: u32, // offset=4
    pub codec: u32, // offset=8
    _pad_0: [u8; 4],
    pub min: i64, // offset=16
    pub max: i64, // offset=24
    pub step_or_mask: u64, // offset=32
    pub value: i64, // offset=40
    pub v4l2_id: u32, // offset=48
    pub hfi_id: u32, // offset=52
    pub flags: u32, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_platform_inst_capability {}
const _: [(); 64] = [(); core::mem::size_of::<msm_platform_inst_capability>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_platform_inst_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_platform_inst_capability, cap_id)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_platform_inst_capability, domain)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_platform_inst_capability, codec)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_platform_inst_capability, min)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_platform_inst_capability, max)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_platform_inst_capability, step_or_mask)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_platform_inst_capability, value)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_platform_inst_capability, v4l2_id)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_platform_inst_capability, hfi_id)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_platform_inst_capability, flags)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub union msm_v4l2_cmd {
    pub _kforge_size_pad: [u8; 72],
}
unsafe impl Sync for msm_v4l2_cmd {}
const _: [(); 72] = [(); core::mem::size_of::<msm_v4l2_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_v4l2_cmd>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vdec_prop_type_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=8
}
unsafe impl Sync for msm_vdec_prop_type_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vdec_prop_type_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vdec_prop_type_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vdec_prop_type_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vdec_prop_type_handle, handle)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_venc_prop_type_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=8
}
unsafe impl Sync for msm_venc_prop_type_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_venc_prop_type_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_venc_prop_type_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_venc_prop_type_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_venc_prop_type_handle, handle)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_buf_type_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst) -> u32>, // offset=8
}
unsafe impl Sync for msm_vidc_buf_type_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_buf_type_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_buf_type_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_buf_type_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_buf_type_handle, handle)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_buffer {
    pub list: list_head, // offset=0
    pub inst: *mut msm_vidc_inst, // offset=16
    pub r#type: u32, // offset=24
    pub region: u32, // offset=28
    pub index: u32, // offset=32
    pub fd: i32, // offset=36
    pub buffer_size: u32, // offset=40
    pub data_offset: u32, // offset=44
    pub data_size: u32, // offset=48
    _pad_0: [u8; 4],
    pub device_addr: u64, // offset=56
    pub flags: u32, // offset=64
    _pad_1: [u8; 4],
    pub timestamp: u64, // offset=72
    pub attr: u32, // offset=80
    _pad_2: [u8; 4],
    pub dmabuf: *mut core::ffi::c_void, // offset=88
    pub sg_table: *mut sg_table, // offset=96
    pub attach: *mut dma_buf_attachment, // offset=104
    _pad_3: [u8; 8],
    pub fence_id: u64, // offset=120
    pub start_time_ms: u32, // offset=128
    pub end_time_ms: u32, // offset=132
}
unsafe impl Sync for msm_vidc_buffer {}
impl msm_vidc_buffer {
    #[inline(always)]
    pub const unsafe fn __bf_get_dbuf_get(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(112);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_dbuf_get(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(112);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 136] = [(); core::mem::size_of::<msm_vidc_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_buffer, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_buffer, inst)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_buffer, r#type)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_vidc_buffer, region)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_buffer, index)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_vidc_buffer, fd)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_buffer, buffer_size)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_vidc_buffer, data_offset)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_buffer, data_size)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_buffer, device_addr)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_buffer, flags)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_buffer, timestamp)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_buffer, attr)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_buffer, dmabuf)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_buffer, sg_table)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_buffer, attach)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_vidc_buffer, fence_id)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_vidc_buffer, start_time_ms)];
const _: [(); 132] = [(); core::mem::offset_of!(msm_vidc_buffer, end_time_ms)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_buffer_stats {
    pub list: list_head, // offset=0
    pub frame_num: u32, // offset=16
    _pad_0: [u8; 4],
    pub timestamp: u64, // offset=24
    pub etb_time_ms: u32, // offset=32
    pub ebd_time_ms: u32, // offset=36
    pub ftb_time_ms: u32, // offset=40
    pub fbd_time_ms: u32, // offset=44
    pub data_size: u32, // offset=48
    pub flags: u32, // offset=52
    pub ts_offset: u32, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_vidc_buffer_stats {}
const _: [(); 64] = [(); core::mem::size_of::<msm_vidc_buffer_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_buffer_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, frame_num)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, timestamp)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, etb_time_ms)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, ebd_time_ms)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, ftb_time_ms)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, fbd_time_ms)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, data_size)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_buffer_stats, ts_offset)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_buffers {
    pub list: list_head, // offset=0
    pub min_count: u32, // offset=16
    pub extra_count: u32, // offset=20
    pub actual_count: u32, // offset=24
    pub size: u32, // offset=28
    pub reuse: bool, // offset=32
    _pad_0: [u8; 7],
}
unsafe impl Sync for msm_vidc_buffers {}
const _: [(); 40] = [(); core::mem::size_of::<msm_vidc_buffers>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_buffers>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_buffers, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_buffers, min_count)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_buffers, extra_count)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_buffers, actual_count)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_vidc_buffers, size)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_buffers, reuse)];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_buffers_info {
    pub input: msm_vidc_buffers, // offset=0
    pub output: msm_vidc_buffers, // offset=40
    pub read_only: msm_vidc_buffers, // offset=80
    pub input_meta: msm_vidc_buffers, // offset=120
    pub output_meta: msm_vidc_buffers, // offset=160
    pub bin: msm_vidc_buffers, // offset=200
    pub arp: msm_vidc_buffers, // offset=240
    pub comv: msm_vidc_buffers, // offset=280
    pub non_comv: msm_vidc_buffers, // offset=320
    pub line: msm_vidc_buffers, // offset=360
    pub dpb: msm_vidc_buffers, // offset=400
    pub persist: msm_vidc_buffers, // offset=440
    pub vpss: msm_vidc_buffers, // offset=480
    pub partial_data: msm_vidc_buffers, // offset=520
}
unsafe impl Sync for msm_vidc_buffers_info {}
const _: [(); 560] = [(); core::mem::size_of::<msm_vidc_buffers_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_buffers_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_buffers_info, input)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_buffers_info, output)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_buffers_info, read_only)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_vidc_buffers_info, input_meta)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_vidc_buffers_info, output_meta)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_vidc_buffers_info, bin)];
const _: [(); 240] = [(); core::mem::offset_of!(msm_vidc_buffers_info, arp)];
const _: [(); 280] = [(); core::mem::offset_of!(msm_vidc_buffers_info, comv)];
const _: [(); 320] = [(); core::mem::offset_of!(msm_vidc_buffers_info, non_comv)];
const _: [(); 360] = [(); core::mem::offset_of!(msm_vidc_buffers_info, line)];
const _: [(); 400] = [(); core::mem::offset_of!(msm_vidc_buffers_info, dpb)];
const _: [(); 440] = [(); core::mem::offset_of!(msm_vidc_buffers_info, persist)];
const _: [(); 480] = [(); core::mem::offset_of!(msm_vidc_buffers_info, vpss)];
const _: [(); 520] = [(); core::mem::offset_of!(msm_vidc_buffers_info, partial_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_compat_handle {
    pub compat: *const u8, // offset=0
    pub init_platform: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=8
    pub init_iris: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=16
}
unsafe impl Sync for msm_vidc_compat_handle {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_compat_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_compat_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_compat_handle, compat)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_compat_handle, init_platform)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_compat_handle, init_iris)];

// kernel-abi | clang sizeof=6472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core {
    pub pdev: *mut platform_device, // offset=0
    pub vdev: [msm_video_device; 2], // offset=8
    pub v4l2_dev: v4l2_device, // offset=2504
    pub media_dev: media_device, // offset=2624
    pub instances: list_head, // offset=3288
    pub dangling_instances: list_head, // offset=3304
    pub debugfs_parent: *mut dentry, // offset=3320
    pub debugfs_root: *mut dentry, // offset=3328
    pub fw_version: [u8; 128], // offset=3336
    pub state: u32, // offset=3464
    _pad_0: [u8; 4],
    pub state_handle: Option<unsafe extern "C" fn(*mut msm_vidc_core, u32, *mut msm_vidc_event_data) -> i32>, // offset=3472
    pub sub_state: u32, // offset=3480
    pub sub_state_name: [u8; 128], // offset=3484
    _pad_1: [u8; 4],
    pub lock: mutex, // offset=3616
    pub platform: *mut msm_vidc_platform, // offset=3640
    pub intr_status: u32, // offset=3648
    pub spur_count: u32, // offset=3652
    pub reg_count: u32, // offset=3656
    pub enc_codecs_count: u32, // offset=3660
    pub dec_codecs_count: u32, // offset=3664
    _pad_2: [u8; 4],
    pub capabilities: [msm_vidc_core_capability; 46], // offset=3672
    pub inst_caps: *mut msm_vidc_inst_capability, // offset=4408
    pub sfr: msm_vidc_mem_addr, // offset=4416
    pub iface_q_table: msm_vidc_mem_addr, // offset=4560
    pub mmap_buf: msm_vidc_mem_addr, // offset=4704
    pub aon_reg: msm_vidc_mem_addr, // offset=4848
    pub fence_reg: msm_vidc_mem_addr, // offset=4992
    pub qtimer_reg: msm_vidc_mem_addr, // offset=5136
    pub iface_queues: [msm_vidc_iface_q_info; 3], // offset=5280
    pub pm_work: delayed_work, // offset=5736
    pub pm_workq: *mut workqueue_struct, // offset=5824
    pub batch_workq: *mut workqueue_struct, // offset=5832
    pub fw_unload_work: delayed_work, // offset=5840
    pub ssr_work: work_struct, // offset=5928
    pub power: msm_vidc_core_power, // offset=5960
    pub ssr: msm_vidc_ssr, // offset=5984
    pub debug_enable_crc: bool, // offset=5996
    _pad_3: [u8; 3],
    pub hfi_debug_config: u32, // offset=6000
    pub skip_pc_count: u32, // offset=6004
    _pad_4: [u8; 8],
    pub packet: *mut u8, // offset=6016
    pub packet_size: u32, // offset=6024
    _pad_5: [u8; 4],
    pub response_packet: *mut u8, // offset=6032
    pub v4l2_file_ops: *mut v4l2_file_operations, // offset=6040
    pub v4l2_ioctl_ops_enc: *mut v4l2_ioctl_ops, // offset=6048
    pub v4l2_ioctl_ops_dec: *mut v4l2_ioctl_ops, // offset=6056
    pub v4l2_ctrl_ops: *mut v4l2_ctrl_ops, // offset=6064
    pub vb2_ops: *mut vb2_ops, // offset=6072
    pub vb2_mem_ops: *mut vb2_mem_ops, // offset=6080
    pub v4l2_m2m_ops: *mut v4l2_m2m_ops, // offset=6088
    pub venus_ops: *mut msm_vidc_venus_ops, // offset=6096
    pub res_ops: *const msm_vidc_resources_ops, // offset=6104
    pub session_ops: *mut msm_vidc_session_ops, // offset=6112
    pub mem_ops: *const msm_vidc_memory_ops, // offset=6120
    pub media_device_ops: *mut media_device_ops, // offset=6128
    pub fence_ops: *const msm_vidc_fence_ops, // offset=6136
    pub header_id: u32, // offset=6144
    pub packet_id: u32, // offset=6148
    pub sys_init_id: u32, // offset=6152
    _pad_6: [u8; 4],
    pub synx_fence_data: msm_vidc_synx_fence_data, // offset=6160
    pub irq: u32, // offset=6304
    _pad_7: [u8; 4],
    pub register_base_addr: *mut u8, // offset=6312
    pub fw_cookie: i32, // offset=6320
    pub is_subcache_set_to_fw: bool, // offset=6324
    _pad_8: [u8; 3],
    pub bus_tbl: *mut bus_info, // offset=6328
    pub bus_tbl_count: u32, // offset=6336
    _pad_9: [u8; 4],
    pub clock_tbl: *mut clock_info, // offset=6344
    pub clock_tbl_count: u32, // offset=6352
    _pad_10: [u8; 4],
    pub reset_tbl: *mut reset_info, // offset=6360
    pub reset_tbl_count: u32, // offset=6368
    _pad_11: [u8; 4],
    pub subcache_tbl: *mut subcache_info, // offset=6376
    pub subcache_tbl_count: u32, // offset=6384
    _pad_12: [u8; 4],
    pub regulator_tbl: *mut regulator_info, // offset=6392
    pub regulator_tbl_count: u32, // offset=6400
    _pad_13: [u8; 4],
    pub power_domain_tbl: *mut power_domain_info, // offset=6408
    pub power_domain_tbl_count: u32, // offset=6416
    _pad_14: [u8; 4],
    pub context_bank_tbl: *mut context_bank_info, // offset=6424
    pub context_bank_tbl_count: u32, // offset=6432
    _pad_15: [u8; 4],
    pub device_region_tbl: *mut device_region_info, // offset=6440
    pub device_region_tbl_count: u32, // offset=6448
    _pad_16: [u8; 4],
    pub freq_tbl: *mut frequency_table, // offset=6456
    pub freq_tbl_count: u32, // offset=6464
    _pad_17: [u8; 4],
}
unsafe impl Sync for msm_vidc_core {}
const _: [(); 6472] = [(); core::mem::size_of::<msm_vidc_core>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core, vdev)];
const _: [(); 2504] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_dev)];
const _: [(); 2624] = [(); core::mem::offset_of!(msm_vidc_core, media_dev)];
const _: [(); 3288] = [(); core::mem::offset_of!(msm_vidc_core, instances)];
const _: [(); 3304] = [(); core::mem::offset_of!(msm_vidc_core, dangling_instances)];
const _: [(); 3320] = [(); core::mem::offset_of!(msm_vidc_core, debugfs_parent)];
const _: [(); 3328] = [(); core::mem::offset_of!(msm_vidc_core, debugfs_root)];
const _: [(); 3336] = [(); core::mem::offset_of!(msm_vidc_core, fw_version)];
const _: [(); 3464] = [(); core::mem::offset_of!(msm_vidc_core, state)];
const _: [(); 3472] = [(); core::mem::offset_of!(msm_vidc_core, state_handle)];
const _: [(); 3480] = [(); core::mem::offset_of!(msm_vidc_core, sub_state)];
const _: [(); 3484] = [(); core::mem::offset_of!(msm_vidc_core, sub_state_name)];
const _: [(); 3616] = [(); core::mem::offset_of!(msm_vidc_core, lock)];
const _: [(); 3640] = [(); core::mem::offset_of!(msm_vidc_core, platform)];
const _: [(); 3648] = [(); core::mem::offset_of!(msm_vidc_core, intr_status)];
const _: [(); 3652] = [(); core::mem::offset_of!(msm_vidc_core, spur_count)];
const _: [(); 3656] = [(); core::mem::offset_of!(msm_vidc_core, reg_count)];
const _: [(); 3660] = [(); core::mem::offset_of!(msm_vidc_core, enc_codecs_count)];
const _: [(); 3664] = [(); core::mem::offset_of!(msm_vidc_core, dec_codecs_count)];
const _: [(); 3672] = [(); core::mem::offset_of!(msm_vidc_core, capabilities)];
const _: [(); 4408] = [(); core::mem::offset_of!(msm_vidc_core, inst_caps)];
const _: [(); 4416] = [(); core::mem::offset_of!(msm_vidc_core, sfr)];
const _: [(); 4560] = [(); core::mem::offset_of!(msm_vidc_core, iface_q_table)];
const _: [(); 4704] = [(); core::mem::offset_of!(msm_vidc_core, mmap_buf)];
const _: [(); 4848] = [(); core::mem::offset_of!(msm_vidc_core, aon_reg)];
const _: [(); 4992] = [(); core::mem::offset_of!(msm_vidc_core, fence_reg)];
const _: [(); 5136] = [(); core::mem::offset_of!(msm_vidc_core, qtimer_reg)];
const _: [(); 5280] = [(); core::mem::offset_of!(msm_vidc_core, iface_queues)];
const _: [(); 5736] = [(); core::mem::offset_of!(msm_vidc_core, pm_work)];
const _: [(); 5824] = [(); core::mem::offset_of!(msm_vidc_core, pm_workq)];
const _: [(); 5832] = [(); core::mem::offset_of!(msm_vidc_core, batch_workq)];
const _: [(); 5840] = [(); core::mem::offset_of!(msm_vidc_core, fw_unload_work)];
const _: [(); 5928] = [(); core::mem::offset_of!(msm_vidc_core, ssr_work)];
const _: [(); 5960] = [(); core::mem::offset_of!(msm_vidc_core, power)];
const _: [(); 5984] = [(); core::mem::offset_of!(msm_vidc_core, ssr)];
const _: [(); 5996] = [(); core::mem::offset_of!(msm_vidc_core, debug_enable_crc)];
const _: [(); 6000] = [(); core::mem::offset_of!(msm_vidc_core, hfi_debug_config)];
const _: [(); 6004] = [(); core::mem::offset_of!(msm_vidc_core, skip_pc_count)];
const _: [(); 6016] = [(); core::mem::offset_of!(msm_vidc_core, packet)];
const _: [(); 6024] = [(); core::mem::offset_of!(msm_vidc_core, packet_size)];
const _: [(); 6032] = [(); core::mem::offset_of!(msm_vidc_core, response_packet)];
const _: [(); 6040] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_file_ops)];
const _: [(); 6048] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_ioctl_ops_enc)];
const _: [(); 6056] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_ioctl_ops_dec)];
const _: [(); 6064] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_ctrl_ops)];
const _: [(); 6072] = [(); core::mem::offset_of!(msm_vidc_core, vb2_ops)];
const _: [(); 6080] = [(); core::mem::offset_of!(msm_vidc_core, vb2_mem_ops)];
const _: [(); 6088] = [(); core::mem::offset_of!(msm_vidc_core, v4l2_m2m_ops)];
const _: [(); 6096] = [(); core::mem::offset_of!(msm_vidc_core, venus_ops)];
const _: [(); 6104] = [(); core::mem::offset_of!(msm_vidc_core, res_ops)];
const _: [(); 6112] = [(); core::mem::offset_of!(msm_vidc_core, session_ops)];
const _: [(); 6120] = [(); core::mem::offset_of!(msm_vidc_core, mem_ops)];
const _: [(); 6128] = [(); core::mem::offset_of!(msm_vidc_core, media_device_ops)];
const _: [(); 6136] = [(); core::mem::offset_of!(msm_vidc_core, fence_ops)];
const _: [(); 6144] = [(); core::mem::offset_of!(msm_vidc_core, header_id)];
const _: [(); 6148] = [(); core::mem::offset_of!(msm_vidc_core, packet_id)];
const _: [(); 6152] = [(); core::mem::offset_of!(msm_vidc_core, sys_init_id)];
const _: [(); 6160] = [(); core::mem::offset_of!(msm_vidc_core, synx_fence_data)];
const _: [(); 6304] = [(); core::mem::offset_of!(msm_vidc_core, irq)];
const _: [(); 6312] = [(); core::mem::offset_of!(msm_vidc_core, register_base_addr)];
const _: [(); 6320] = [(); core::mem::offset_of!(msm_vidc_core, fw_cookie)];
const _: [(); 6324] = [(); core::mem::offset_of!(msm_vidc_core, is_subcache_set_to_fw)];
const _: [(); 6328] = [(); core::mem::offset_of!(msm_vidc_core, bus_tbl)];
const _: [(); 6336] = [(); core::mem::offset_of!(msm_vidc_core, bus_tbl_count)];
const _: [(); 6344] = [(); core::mem::offset_of!(msm_vidc_core, clock_tbl)];
const _: [(); 6352] = [(); core::mem::offset_of!(msm_vidc_core, clock_tbl_count)];
const _: [(); 6360] = [(); core::mem::offset_of!(msm_vidc_core, reset_tbl)];
const _: [(); 6368] = [(); core::mem::offset_of!(msm_vidc_core, reset_tbl_count)];
const _: [(); 6376] = [(); core::mem::offset_of!(msm_vidc_core, subcache_tbl)];
const _: [(); 6384] = [(); core::mem::offset_of!(msm_vidc_core, subcache_tbl_count)];
const _: [(); 6392] = [(); core::mem::offset_of!(msm_vidc_core, regulator_tbl)];
const _: [(); 6400] = [(); core::mem::offset_of!(msm_vidc_core, regulator_tbl_count)];
const _: [(); 6408] = [(); core::mem::offset_of!(msm_vidc_core, power_domain_tbl)];
const _: [(); 6416] = [(); core::mem::offset_of!(msm_vidc_core, power_domain_tbl_count)];
const _: [(); 6424] = [(); core::mem::offset_of!(msm_vidc_core, context_bank_tbl)];
const _: [(); 6432] = [(); core::mem::offset_of!(msm_vidc_core, context_bank_tbl_count)];
const _: [(); 6440] = [(); core::mem::offset_of!(msm_vidc_core, device_region_tbl)];
const _: [(); 6448] = [(); core::mem::offset_of!(msm_vidc_core, device_region_tbl_count)];
const _: [(); 6456] = [(); core::mem::offset_of!(msm_vidc_core, freq_tbl)];
const _: [(); 6464] = [(); core::mem::offset_of!(msm_vidc_core, freq_tbl_count)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core_capability {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub value: i64, // offset=8
}
unsafe impl Sync for msm_vidc_core_capability {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_core_capability>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_core_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core_capability, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core_capability, value)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core_hfi_range {
    pub begin: u32, // offset=0
    pub end: u32, // offset=4
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut hfi_packet) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_core_hfi_range {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_core_hfi_range>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_core_hfi_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core_hfi_range, begin)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_core_hfi_range, end)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core_hfi_range, handle)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core_power {
    pub clk_freq: u64, // offset=0
    pub bw_ddr: u64, // offset=8
    pub bw_llcc: u64, // offset=16
}
unsafe impl Sync for msm_vidc_core_power {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_core_power>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_core_power>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core_power, clk_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core_power, bw_ddr)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_core_power, bw_llcc)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core_state_allow {
    pub from: u32, // offset=0
    pub to: u32, // offset=4
    pub allow: u32, // offset=8
}
unsafe impl Sync for msm_vidc_core_state_allow {}
const _: [(); 12] = [(); core::mem::size_of::<msm_vidc_core_state_allow>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_core_state_allow>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core_state_allow, from)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_core_state_allow, to)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core_state_allow, allow)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_core_state_handle {
    pub state: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_core, u32, *mut msm_vidc_event_data) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_core_state_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_core_state_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_core_state_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_core_state_handle, state)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_core_state_handle, handle)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_csc_coeff {
    pub vpe_csc_custom_matrix_coeff: *mut u32, // offset=0
    pub vpe_csc_custom_bias_coeff: *mut u32, // offset=8
    pub vpe_csc_custom_limit_coeff: *mut u32, // offset=16
}
unsafe impl Sync for msm_vidc_csc_coeff {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_csc_coeff>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_csc_coeff>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_csc_coeff, vpe_csc_custom_matrix_coeff)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_csc_coeff, vpe_csc_custom_bias_coeff)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_csc_coeff, vpe_csc_custom_limit_coeff)];

// kernel-abi | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_ctrl_data {
    pub skip_s_ctrl: bool, // offset=0
}
unsafe impl Sync for msm_vidc_ctrl_data {}
const _: [(); 1] = [(); core::mem::size_of::<msm_vidc_ctrl_data>()];
const _: [(); 1] = [(); core::mem::align_of::<msm_vidc_ctrl_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_ctrl_data, skip_s_ctrl)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_debug {
    pub pdata: [profile_data; 1], // offset=0
    _pad_0: [u8; 4],
    pub samples: u32, // offset=108
}
unsafe impl Sync for msm_vidc_debug {}
const _: [(); 112] = [(); core::mem::size_of::<msm_vidc_debug>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_debug>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_debug, pdata)];
const _: [(); 108] = [(); core::mem::offset_of!(msm_vidc_debug, samples)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_decode_batch {
    pub enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub size: u32, // offset=4
    pub work: delayed_work, // offset=8
}
unsafe impl Sync for msm_vidc_decode_batch {}
const _: [(); 96] = [(); core::mem::size_of::<msm_vidc_decode_batch>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_decode_batch>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_decode_batch, enable)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_decode_batch, size)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_decode_batch, work)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_decode_vpp_delay {
    pub enable: bool, // offset=0
    _pad_0: [u8; 3],
    pub size: u32, // offset=4
}
unsafe impl Sync for msm_vidc_decode_vpp_delay {}
const _: [(); 8] = [(); core::mem::size_of::<msm_vidc_decode_vpp_delay>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_decode_vpp_delay>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_decode_vpp_delay, enable)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_decode_vpp_delay, size)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_efuse_data {
    pub start_address: u32, // offset=0
    pub size: u32, // offset=4
    pub mask: u32, // offset=8
    pub shift: u32, // offset=12
    pub purpose: u32, // offset=16
}
unsafe impl Sync for msm_vidc_efuse_data {}
const _: [(); 20] = [(); core::mem::size_of::<msm_vidc_efuse_data>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_efuse_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_efuse_data, start_address)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_efuse_data, size)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_efuse_data, mask)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_efuse_data, shift)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_efuse_data, purpose)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_event_data {
    pub edata: __anon_rec_fd892c0983de, // offset=0
}
unsafe impl Sync for msm_vidc_event_data {}
const _: [(); 8] = [(); core::mem::size_of::<msm_vidc_event_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_event_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_event_data, edata)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_fence {
    pub list: list_head, // offset=0
    pub dma_fence: dma_fence, // offset=16
    pub name: [u8; 128], // offset=80
    pub lock: spinlock, // offset=208
    _pad_0: [u8; 4],
    pub sync_file: *mut sync_file, // offset=216
    pub fd: i32, // offset=224
    _pad_1: [u8; 4],
    pub fence_id: u64, // offset=232
    _pad_2: [u8; 8],
}
unsafe impl Sync for msm_vidc_fence {}
const _: [(); 248] = [(); core::mem::size_of::<msm_vidc_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_fence, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_fence, dma_fence)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_fence, name)];
const _: [(); 208] = [(); core::mem::offset_of!(msm_vidc_fence, lock)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_vidc_fence, sync_file)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_vidc_fence, fd)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_vidc_fence, fence_id)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_fence_context {
    pub name: [u8; 128], // offset=0
    pub ctx_num: u64, // offset=128
    pub seq_num: u64, // offset=136
}
unsafe impl Sync for msm_vidc_fence_context {}
const _: [(); 144] = [(); core::mem::size_of::<msm_vidc_fence_context>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_fence_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_fence_context, name)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_vidc_fence_context, ctx_num)];
const _: [(); 136] = [(); core::mem::offset_of!(msm_vidc_fence_context, seq_num)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_fence_ops {
    pub fence_register: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=0
    pub fence_deregister: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=8
    pub fence_create: Option<unsafe extern "C" fn(*mut msm_vidc_inst) -> *mut msm_vidc_fence>, // offset=16
    pub fence_create_fd: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut msm_vidc_fence) -> i32>, // offset=24
    pub fence_destroy: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u64)>, // offset=32
    pub fence_signal: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u64) -> i32>, // offset=40
    _pad_0: [u8; 8],
}
unsafe impl Sync for msm_vidc_fence_ops {}
const _: [(); 56] = [(); core::mem::size_of::<msm_vidc_fence_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_fence_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_register)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_deregister)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_create)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_create_fd)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_destroy)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_fence_ops, fence_signal)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_format_capability {
    pub codec_info: *mut codec_info, // offset=0
    pub codec_info_size: u32, // offset=8
    _pad_0: [u8; 4],
    pub color_format_info: *mut color_format_info, // offset=16
    pub color_format_info_size: u32, // offset=24
    _pad_1: [u8; 4],
    pub color_prim_info: *mut color_primaries_info, // offset=32
    pub color_prim_info_size: u32, // offset=40
    _pad_2: [u8; 4],
    pub transfer_char_info: *mut transfer_char_info, // offset=48
    pub transfer_char_info_size: u32, // offset=56
    _pad_3: [u8; 4],
    pub matrix_coeff_info: *mut matrix_coeff_info, // offset=64
    pub matrix_coeff_info_size: u32, // offset=72
    _pad_4: [u8; 4],
}
unsafe impl Sync for msm_vidc_format_capability {}
const _: [(); 80] = [(); core::mem::size_of::<msm_vidc_format_capability>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_format_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_format_capability, codec_info)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_format_capability, codec_info_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_format_capability, color_format_info)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_format_capability, color_format_info_size)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_format_capability, color_prim_info)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_format_capability, color_prim_info_size)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_format_capability, transfer_char_info)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_format_capability, transfer_char_info_size)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_format_capability, matrix_coeff_info)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_format_capability, matrix_coeff_info_size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_fw_query_params {
    pub hfi_prop_name: u32, // offset=0
    pub port: u32, // offset=4
}
unsafe impl Sync for msm_vidc_fw_query_params {}
const _: [(); 8] = [(); core::mem::size_of::<msm_vidc_fw_query_params>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_fw_query_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_fw_query_params, hfi_prop_name)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_fw_query_params, port)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_hfi_buffer_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut hfi_buffer) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_hfi_buffer_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_hfi_buffer_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_hfi_buffer_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_hfi_buffer_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_hfi_buffer_handle, handle)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_hfi_frame_info {
    pub picture_type: u32, // offset=0
    pub no_output: u32, // offset=4
    pub subframe_input: u32, // offset=8
    pub cr: u32, // offset=12
    pub cf: u32, // offset=16
    pub data_corrupt: u32, // offset=20
    pub overflow: u32, // offset=24
    pub fence_id: u32, // offset=28
    pub fence_error: u32, // offset=32
    pub av1_tile_rows_columns: u32, // offset=36
    pub av1_non_uniform_tile_spacing: bool, // offset=40
    _pad_0: [u8; 3],
}
unsafe impl Sync for msm_vidc_hfi_frame_info {}
const _: [(); 44] = [(); core::mem::size_of::<msm_vidc_hfi_frame_info>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_hfi_frame_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, picture_type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, no_output)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, subframe_input)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, cr)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, cf)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, data_corrupt)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, overflow)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, fence_id)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, fence_error)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, av1_tile_rows_columns)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_hfi_frame_info, av1_non_uniform_tile_spacing)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_hfi_packet_handle {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut hfi_packet) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_hfi_packet_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_hfi_packet_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_hfi_packet_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_hfi_packet_handle, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_hfi_packet_handle, handle)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_iface_q_info {
    pub q_hdr: *mut core::ffi::c_void, // offset=0
    pub q_array: msm_vidc_mem_addr, // offset=8
}
unsafe impl Sync for msm_vidc_iface_q_info {}
const _: [(); 152] = [(); core::mem::size_of::<msm_vidc_iface_q_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_iface_q_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_iface_q_info, q_hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_iface_q_info, q_array)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_input_cr_data {
    pub list: list_head, // offset=0
    pub index: u32, // offset=16
    pub input_cr: u32, // offset=20
}
unsafe impl Sync for msm_vidc_input_cr_data {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_input_cr_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_input_cr_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_input_cr_data, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_input_cr_data, index)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_input_cr_data, input_cr)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_input_timer {
    pub list: list_head, // offset=0
    pub time_us: u64, // offset=16
}
unsafe impl Sync for msm_vidc_input_timer {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_input_timer>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_input_timer>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_input_timer, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_input_timer, time_us)];

// kernel-abi | clang sizeof=35328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_inst {
    pub list: list_head, // offset=0
    pub lock: mutex, // offset=16
    pub ctx_q_lock: mutex, // offset=40
    pub client_lock: mutex, // offset=64
    pub state: u32, // offset=88
    _pad_0: [u8; 4],
    pub event_handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32, *mut core::ffi::c_void) -> i32>, // offset=96
    pub sub_state: u32, // offset=104
    pub sub_state_name: [u8; 128], // offset=108
    pub domain: u32, // offset=236
    pub codec: u32, // offset=240
    _pad_1: [u8; 4],
    pub core: *mut core::ffi::c_void, // offset=248
    pub kref: kref, // offset=256
    pub session_id: u32, // offset=260
    pub debug_str: [u8; 24], // offset=264
    pub packet: *mut core::ffi::c_void, // offset=288
    pub packet_size: u32, // offset=296
    _pad_2: [u8; 4],
    pub fmts: [v4l2_format; 5], // offset=304
    pub ctrl_handler: v4l2_ctrl_handler, // offset=1344
    pub fh: v4l2_fh, // offset=1544
    pub filp: *mut file, // offset=1680
    pub m2m_dev: *mut v4l2_m2m_dev, // offset=1688
    pub m2m_ctx: *mut v4l2_m2m_ctx, // offset=1696
    pub num_ctrls: u32, // offset=1704
    pub hfi_rc_type: u32, // offset=1708
    pub hfi_layer_type: u32, // offset=1712
    pub request: bool, // offset=1716
    _pad_3: [u8; 3],
    pub bufq: [buf_queue; 5], // offset=1720
    pub crop: msm_vidc_rectangle, // offset=1760
    pub compose: msm_vidc_rectangle, // offset=1776
    pub power: msm_vidc_power, // offset=1792
    pub bus_data: vidc_bus_vote_data, // offset=1872
    pub pool: [msm_memory_pool; 7], // offset=1976
    pub buffers: msm_vidc_buffers_info, // offset=2312
    pub mem_info: msm_vidc_mem_list_info, // offset=2872
    pub timestamps: msm_vidc_timestamps, // offset=3016
    pub ts_reorder: msm_vidc_timestamps, // offset=3048
    pub subcr_params: [msm_vidc_subscription_params; 5], // offset=3080
    pub hfi_frame_info: msm_vidc_hfi_frame_info, // offset=3360
    _pad_4: [u8; 4],
    pub decode_batch: msm_vidc_decode_batch, // offset=3408
    pub decode_vpp_delay: msm_vidc_decode_vpp_delay, // offset=3504
    _pad_5: [u8; 16],
    pub stats_work: delayed_work, // offset=3528
    pub stability_work: work_struct, // offset=3616
    pub stability: msm_vidc_stability, // offset=3648
    _pad_6: [u8; 4],
    pub workq: *mut workqueue_struct, // offset=3664
    pub enc_input_crs: list_head, // offset=3672
    pub dmabuf_tracker: list_head, // offset=3688
    pub input_timer_list: list_head, // offset=3704
    pub caps_list: list_head, // offset=3720
    pub children_list: list_head, // offset=3736
    pub firmware_list: list_head, // offset=3752
    pub pending_pkts: list_head, // offset=3768
    pub fence_list: list_head, // offset=3784
    pub buffer_stats_list: list_head, // offset=3800
    pub once_per_session_set: bool, // offset=3816
    pub ipsc_properties_set: bool, // offset=3817
    pub opsc_properties_set: bool, // offset=3818
    pub caps_list_prepared: bool, // offset=3819
    _pad_7: [u8; 4],
    pub debugfs_root: *mut dentry, // offset=3824
    pub debug: msm_vidc_debug, // offset=3832
    pub debug_count: debug_buf_count, // offset=3944
    pub stats: msm_vidc_statistics, // offset=3976
    pub capabilities: [msm_vidc_inst_cap; 183], // offset=4032
    pub completions: [completion; 3], // offset=34776
    pub fence_context: msm_vidc_fence_context, // offset=34872
    pub active: bool, // offset=35016
    _pad_8: [u8; 7],
    pub last_active_time_ns: u64, // offset=35024
    pub initial_time_us: u64, // offset=35032
    pub max_input_data_size: u32, // offset=35040
    pub dpb_list_payload: [u32; 64], // offset=35044
    pub input_dpb_list_enabled: bool, // offset=35300
    pub output_dpb_list_enabled: bool, // offset=35301
    _pad_9: [u8; 2],
    pub auto_framerate: u32, // offset=35304
    pub max_rate: u32, // offset=35308
    pub has_bframe: bool, // offset=35312
    pub ir_enabled: bool, // offset=35313
    _pad_10: [u8; 2],
    pub adjust_priority: u32, // offset=35316
    pub iframe: bool, // offset=35320
    _pad_11: [u8; 3],
    pub fw_min_count: u32, // offset=35324
}
unsafe impl Sync for msm_vidc_inst {}
const _: [(); 35328] = [(); core::mem::size_of::<msm_vidc_inst>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_inst>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_inst, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_inst, lock)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_inst, ctx_q_lock)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_inst, client_lock)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_inst, state)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_inst, event_handle)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_inst, sub_state)];
const _: [(); 108] = [(); core::mem::offset_of!(msm_vidc_inst, sub_state_name)];
const _: [(); 236] = [(); core::mem::offset_of!(msm_vidc_inst, domain)];
const _: [(); 240] = [(); core::mem::offset_of!(msm_vidc_inst, codec)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_vidc_inst, core)];
const _: [(); 256] = [(); core::mem::offset_of!(msm_vidc_inst, kref)];
const _: [(); 260] = [(); core::mem::offset_of!(msm_vidc_inst, session_id)];
const _: [(); 264] = [(); core::mem::offset_of!(msm_vidc_inst, debug_str)];
const _: [(); 288] = [(); core::mem::offset_of!(msm_vidc_inst, packet)];
const _: [(); 296] = [(); core::mem::offset_of!(msm_vidc_inst, packet_size)];
const _: [(); 304] = [(); core::mem::offset_of!(msm_vidc_inst, fmts)];
const _: [(); 1344] = [(); core::mem::offset_of!(msm_vidc_inst, ctrl_handler)];
const _: [(); 1544] = [(); core::mem::offset_of!(msm_vidc_inst, fh)];
const _: [(); 1680] = [(); core::mem::offset_of!(msm_vidc_inst, filp)];
const _: [(); 1688] = [(); core::mem::offset_of!(msm_vidc_inst, m2m_dev)];
const _: [(); 1696] = [(); core::mem::offset_of!(msm_vidc_inst, m2m_ctx)];
const _: [(); 1704] = [(); core::mem::offset_of!(msm_vidc_inst, num_ctrls)];
const _: [(); 1708] = [(); core::mem::offset_of!(msm_vidc_inst, hfi_rc_type)];
const _: [(); 1712] = [(); core::mem::offset_of!(msm_vidc_inst, hfi_layer_type)];
const _: [(); 1716] = [(); core::mem::offset_of!(msm_vidc_inst, request)];
const _: [(); 1720] = [(); core::mem::offset_of!(msm_vidc_inst, bufq)];
const _: [(); 1760] = [(); core::mem::offset_of!(msm_vidc_inst, crop)];
const _: [(); 1776] = [(); core::mem::offset_of!(msm_vidc_inst, compose)];
const _: [(); 1792] = [(); core::mem::offset_of!(msm_vidc_inst, power)];
const _: [(); 1872] = [(); core::mem::offset_of!(msm_vidc_inst, bus_data)];
const _: [(); 1976] = [(); core::mem::offset_of!(msm_vidc_inst, pool)];
const _: [(); 2312] = [(); core::mem::offset_of!(msm_vidc_inst, buffers)];
const _: [(); 2872] = [(); core::mem::offset_of!(msm_vidc_inst, mem_info)];
const _: [(); 3016] = [(); core::mem::offset_of!(msm_vidc_inst, timestamps)];
const _: [(); 3048] = [(); core::mem::offset_of!(msm_vidc_inst, ts_reorder)];
const _: [(); 3080] = [(); core::mem::offset_of!(msm_vidc_inst, subcr_params)];
const _: [(); 3360] = [(); core::mem::offset_of!(msm_vidc_inst, hfi_frame_info)];
const _: [(); 3408] = [(); core::mem::offset_of!(msm_vidc_inst, decode_batch)];
const _: [(); 3504] = [(); core::mem::offset_of!(msm_vidc_inst, decode_vpp_delay)];
const _: [(); 3528] = [(); core::mem::offset_of!(msm_vidc_inst, stats_work)];
const _: [(); 3616] = [(); core::mem::offset_of!(msm_vidc_inst, stability_work)];
const _: [(); 3648] = [(); core::mem::offset_of!(msm_vidc_inst, stability)];
const _: [(); 3664] = [(); core::mem::offset_of!(msm_vidc_inst, workq)];
const _: [(); 3672] = [(); core::mem::offset_of!(msm_vidc_inst, enc_input_crs)];
const _: [(); 3688] = [(); core::mem::offset_of!(msm_vidc_inst, dmabuf_tracker)];
const _: [(); 3704] = [(); core::mem::offset_of!(msm_vidc_inst, input_timer_list)];
const _: [(); 3720] = [(); core::mem::offset_of!(msm_vidc_inst, caps_list)];
const _: [(); 3736] = [(); core::mem::offset_of!(msm_vidc_inst, children_list)];
const _: [(); 3752] = [(); core::mem::offset_of!(msm_vidc_inst, firmware_list)];
const _: [(); 3768] = [(); core::mem::offset_of!(msm_vidc_inst, pending_pkts)];
const _: [(); 3784] = [(); core::mem::offset_of!(msm_vidc_inst, fence_list)];
const _: [(); 3800] = [(); core::mem::offset_of!(msm_vidc_inst, buffer_stats_list)];
const _: [(); 3816] = [(); core::mem::offset_of!(msm_vidc_inst, once_per_session_set)];
const _: [(); 3817] = [(); core::mem::offset_of!(msm_vidc_inst, ipsc_properties_set)];
const _: [(); 3818] = [(); core::mem::offset_of!(msm_vidc_inst, opsc_properties_set)];
const _: [(); 3819] = [(); core::mem::offset_of!(msm_vidc_inst, caps_list_prepared)];
const _: [(); 3824] = [(); core::mem::offset_of!(msm_vidc_inst, debugfs_root)];
const _: [(); 3832] = [(); core::mem::offset_of!(msm_vidc_inst, debug)];
const _: [(); 3944] = [(); core::mem::offset_of!(msm_vidc_inst, debug_count)];
const _: [(); 3976] = [(); core::mem::offset_of!(msm_vidc_inst, stats)];
const _: [(); 4032] = [(); core::mem::offset_of!(msm_vidc_inst, capabilities)];
const _: [(); 34776] = [(); core::mem::offset_of!(msm_vidc_inst, completions)];
const _: [(); 34872] = [(); core::mem::offset_of!(msm_vidc_inst, fence_context)];
const _: [(); 35016] = [(); core::mem::offset_of!(msm_vidc_inst, active)];
const _: [(); 35024] = [(); core::mem::offset_of!(msm_vidc_inst, last_active_time_ns)];
const _: [(); 35032] = [(); core::mem::offset_of!(msm_vidc_inst, initial_time_us)];
const _: [(); 35040] = [(); core::mem::offset_of!(msm_vidc_inst, max_input_data_size)];
const _: [(); 35044] = [(); core::mem::offset_of!(msm_vidc_inst, dpb_list_payload)];
const _: [(); 35300] = [(); core::mem::offset_of!(msm_vidc_inst, input_dpb_list_enabled)];
const _: [(); 35301] = [(); core::mem::offset_of!(msm_vidc_inst, output_dpb_list_enabled)];
const _: [(); 35304] = [(); core::mem::offset_of!(msm_vidc_inst, auto_framerate)];
const _: [(); 35308] = [(); core::mem::offset_of!(msm_vidc_inst, max_rate)];
const _: [(); 35312] = [(); core::mem::offset_of!(msm_vidc_inst, has_bframe)];
const _: [(); 35313] = [(); core::mem::offset_of!(msm_vidc_inst, ir_enabled)];
const _: [(); 35316] = [(); core::mem::offset_of!(msm_vidc_inst, adjust_priority)];
const _: [(); 35320] = [(); core::mem::offset_of!(msm_vidc_inst, iframe)];
const _: [(); 35324] = [(); core::mem::offset_of!(msm_vidc_inst, fw_min_count)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_inst_cap {
    pub cap_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub min: i64, // offset=8
    pub max: i64, // offset=16
    pub step_or_mask: u64, // offset=24
    pub value: i64, // offset=32
    pub v4l2_id: u32, // offset=40
    pub hfi_id: u32, // offset=44
    pub flags: u32, // offset=48
    pub children: [u32; 25], // offset=52
    pub adjust: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut v4l2_ctrl) -> i32>, // offset=152
    pub set: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=160
}
unsafe impl Sync for msm_vidc_inst_cap {}
const _: [(); 168] = [(); core::mem::size_of::<msm_vidc_inst_cap>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_inst_cap>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_inst_cap, cap_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_inst_cap, min)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_inst_cap, max)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_inst_cap, step_or_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_inst_cap, value)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_inst_cap, v4l2_id)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_vidc_inst_cap, hfi_id)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_inst_cap, flags)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_vidc_inst_cap, children)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_vidc_inst_cap, adjust)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_vidc_inst_cap, set)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_inst_cap_entry {
    pub list: list_head, // offset=0
    pub cap_id: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_vidc_inst_cap_entry {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_inst_cap_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_inst_cap_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_inst_cap_entry, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_inst_cap_entry, cap_id)];

// kernel-abi | clang sizeof=30752 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_inst_capability {
    pub domain: u32, // offset=0
    pub codec: u32, // offset=4
    pub cap: [msm_vidc_inst_cap; 183], // offset=8
}
unsafe impl Sync for msm_vidc_inst_capability {}
const _: [(); 30752] = [(); core::mem::size_of::<msm_vidc_inst_capability>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_inst_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_inst_capability, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_inst_capability, codec)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_inst_capability, cap)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_inst_hfi_range {
    pub begin: u32, // offset=0
    pub end: u32, // offset=4
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut hfi_packet) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_inst_hfi_range {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_inst_hfi_range>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_inst_hfi_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_inst_hfi_range, begin)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_inst_hfi_range, end)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_inst_hfi_range, handle)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_mem {
    pub list: list_head, // offset=0
    pub r#type: u32, // offset=16
    pub region: u32, // offset=20
    pub size: u32, // offset=24
    _pad_0: [u8; 4],
    pub dmabuf: *mut dma_buf, // offset=32
    pub dmabuf_map: iosys_map, // offset=40
    pub kvaddr: *mut core::ffi::c_void, // offset=56
    pub device_addr: u64, // offset=64
    pub attrs: u64, // offset=72
    pub refcount: u32, // offset=80
    _pad_1: [u8; 4],
    pub table: *mut sg_table, // offset=88
    pub attach: *mut dma_buf_attachment, // offset=96
    pub phys_addr: u64, // offset=104
    pub direction: u32, // offset=112
    _pad_2: [u8; 4],
}
unsafe impl Sync for msm_vidc_mem {}
impl msm_vidc_mem {
    #[inline(always)]
    pub const unsafe fn __bf_get_map_kernel(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_map_kernel(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_secure(this: *const Self) -> u8 {
        let __p = (this as *const u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u8
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_secure(this: *mut Self, __val: u8) {
        let __p = (this as *mut u8).add(28);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 120] = [(); core::mem::size_of::<msm_vidc_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_mem, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_mem, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_mem, region)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_mem, size)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_mem, dmabuf)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_mem, dmabuf_map)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_mem, kvaddr)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_mem, device_addr)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_mem, attrs)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_mem, refcount)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_mem, table)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_mem, attach)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_mem, phys_addr)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_vidc_mem, direction)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_mem_addr {
    pub align_device_addr: u32, // offset=0
    _pad_0: [u8; 4],
    pub align_virtual_addr: *mut u8, // offset=8
    pub mem_size: u32, // offset=16
    _pad_1: [u8; 4],
    pub mem: msm_vidc_mem, // offset=24
}
unsafe impl Sync for msm_vidc_mem_addr {}
const _: [(); 144] = [(); core::mem::size_of::<msm_vidc_mem_addr>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_mem_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_mem_addr, align_device_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_mem_addr, align_virtual_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_mem_addr, mem_size)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_mem_addr, mem)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_mem_list {
    pub list: list_head, // offset=0
}
unsafe impl Sync for msm_vidc_mem_list {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_mem_list>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_mem_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_mem_list, list)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_mem_list_info {
    pub bin: msm_vidc_mem_list, // offset=0
    pub arp: msm_vidc_mem_list, // offset=16
    pub comv: msm_vidc_mem_list, // offset=32
    pub non_comv: msm_vidc_mem_list, // offset=48
    pub line: msm_vidc_mem_list, // offset=64
    pub dpb: msm_vidc_mem_list, // offset=80
    pub persist: msm_vidc_mem_list, // offset=96
    pub vpss: msm_vidc_mem_list, // offset=112
    pub partial_data: msm_vidc_mem_list, // offset=128
}
unsafe impl Sync for msm_vidc_mem_list_info {}
const _: [(); 144] = [(); core::mem::size_of::<msm_vidc_mem_list_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_mem_list_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, bin)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, arp)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, comv)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, non_comv)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, line)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, dpb)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, persist)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, vpss)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_vidc_mem_list_info, partial_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_memory_ops {
    pub dma_buf_get: Option<unsafe extern "C" fn(*mut msm_vidc_inst, i32) -> *mut dma_buf>, // offset=0
    pub dma_buf_put: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut dma_buf)>, // offset=8
    pub dma_buf_put_completely: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut msm_memory_dmabuf)>, // offset=16
    pub dma_buf_attach: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut dma_buf, *mut device) -> *mut dma_buf_attachment>, // offset=24
    pub dma_buf_detach: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut dma_buf, *mut dma_buf_attachment) -> i32>, // offset=32
    pub dma_buf_map_attachment: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut dma_buf_attachment) -> *mut sg_table>, // offset=40
    pub dma_buf_unmap_attachment: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut dma_buf_attachment, *mut sg_table) -> i32>, // offset=48
    pub memory_alloc_map: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=56
    pub memory_unmap_free: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=64
    pub mem_dma_map_page: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=72
    pub mem_dma_unmap_page: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=80
    pub buffer_region: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> u32>, // offset=88
    pub iommu_map: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=96
    pub iommu_unmap: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut msm_vidc_mem) -> i32>, // offset=104
}
unsafe impl Sync for msm_vidc_memory_ops {}
const _: [(); 112] = [(); core::mem::size_of::<msm_vidc_memory_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_memory_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_get)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_put)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_put_completely)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_attach)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_detach)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_map_attachment)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_memory_ops, dma_buf_unmap_attachment)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_memory_ops, memory_alloc_map)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_memory_ops, memory_unmap_free)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_memory_ops, mem_dma_map_page)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_memory_ops, mem_dma_unmap_page)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_memory_ops, buffer_region)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_memory_ops, iommu_map)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_memory_ops, iommu_unmap)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_platform {
    pub data: msm_vidc_platform_data, // offset=0
}
unsafe impl Sync for msm_vidc_platform {}
const _: [(); 512] = [(); core::mem::size_of::<msm_vidc_platform>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_platform>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_platform, data)];

// kernel-abi | clang sizeof=512 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_platform_data {
    pub bw_tbl: *const bw_table, // offset=0
    pub bw_tbl_size: u32, // offset=8
    _pad_0: [u8; 4],
    pub regulator_tbl: *const regulator_table, // offset=16
    pub regulator_tbl_size: u32, // offset=24
    _pad_1: [u8; 4],
    pub pd_tbl: *const pd_table, // offset=32
    pub pd_tbl_size: u32, // offset=40
    _pad_2: [u8; 4],
    pub opp_tbl: *const *const u8, // offset=48
    pub opp_tbl_size: u32, // offset=56
    _pad_3: [u8; 4],
    pub clk_tbl: *const clk_table, // offset=64
    pub clk_tbl_size: u32, // offset=72
    _pad_4: [u8; 4],
    pub clk_rst_tbl: *const clk_rst_table, // offset=80
    pub clk_rst_tbl_size: u32, // offset=88
    _pad_5: [u8; 4],
    pub subcache_tbl: *const subcache_table, // offset=96
    pub subcache_tbl_size: u32, // offset=104
    _pad_6: [u8; 4],
    pub context_bank_tbl: *const context_bank_table, // offset=112
    pub context_bank_tbl_size: u32, // offset=120
    _pad_7: [u8; 4],
    pub freq_tbl: *mut freq_table, // offset=128
    pub freq_tbl_size: u32, // offset=136
    _pad_8: [u8; 4],
    pub reg_prst_tbl: *const reg_preset_table, // offset=144
    pub reg_prst_tbl_size: u32, // offset=152
    _pad_9: [u8; 4],
    pub dev_reg_tbl: *const device_region_table, // offset=160
    pub dev_reg_tbl_size: u32, // offset=168
    _pad_10: [u8; 4],
    pub ubwc_config: *mut msm_vidc_ubwc_config_data, // offset=176
    pub fwname: *const u8, // offset=184
    pub pas_id: u32, // offset=192
    pub supports_mmrm: bool, // offset=196
    _pad_11: [u8; 3],
    pub core_data: *const msm_platform_core_capability, // offset=200
    pub core_data_size: u32, // offset=208
    _pad_12: [u8; 4],
    pub inst_cap_data: *mut msm_platform_inst_capability, // offset=216
    pub inst_cap_data_size: u32, // offset=224
    _pad_13: [u8; 4],
    pub inst_cap_dependency_data: *mut msm_platform_inst_cap_dependency, // offset=232
    pub inst_cap_dependency_data_size: u32, // offset=240
    _pad_14: [u8; 4],
    pub csc_data: msm_vidc_csc_coeff, // offset=248
    pub efuse_data: *mut msm_vidc_efuse_data, // offset=272
    pub efuse_data_size: u32, // offset=280
    pub sku_version: u32, // offset=284
    pub vpu_ver: u32, // offset=288
    _pad_15: [u8; 4],
    pub format_data: *mut msm_vidc_format_capability, // offset=296
    pub psc_avc_tbl: *const u32, // offset=304
    pub psc_avc_tbl_size: u32, // offset=312
    _pad_16: [u8; 4],
    pub psc_hevc_tbl: *const u32, // offset=320
    pub psc_hevc_tbl_size: u32, // offset=328
    _pad_17: [u8; 4],
    pub psc_vp9_tbl: *const u32, // offset=336
    pub psc_vp9_tbl_size: u32, // offset=344
    _pad_18: [u8; 4],
    pub psc_av1_tbl: *const u32, // offset=352
    pub psc_av1_tbl_size: u32, // offset=360
    _pad_19: [u8; 4],
    pub dec_input_prop_avc: *const u32, // offset=368
    pub dec_input_prop_size_avc: u32, // offset=376
    _pad_20: [u8; 4],
    pub dec_input_prop_hevc: *const u32, // offset=384
    pub dec_input_prop_size_hevc: u32, // offset=392
    _pad_21: [u8; 4],
    pub dec_input_prop_vp9: *const u32, // offset=400
    pub dec_input_prop_size_vp9: u32, // offset=408
    _pad_22: [u8; 4],
    pub dec_input_prop_av1: *const u32, // offset=416
    pub dec_input_prop_size_av1: u32, // offset=424
    _pad_23: [u8; 4],
    pub dec_output_prop_avc: *const u32, // offset=432
    pub dec_output_prop_size_avc: u32, // offset=440
    _pad_24: [u8; 4],
    pub dec_output_prop_hevc: *const u32, // offset=448
    pub dec_output_prop_size_hevc: u32, // offset=456
    _pad_25: [u8; 4],
    pub dec_output_prop_vp9: *const u32, // offset=464
    pub dec_output_prop_size_vp9: u32, // offset=472
    _pad_26: [u8; 4],
    pub dec_output_prop_av1: *const u32, // offset=480
    pub dec_output_prop_size_av1: u32, // offset=488
    _pad_27: [u8; 4],
    pub msm_vidc_ssr_type: *const u32, // offset=496
    pub msm_vidc_ssr_type_size: u32, // offset=504
    _pad_28: [u8; 4],
}
unsafe impl Sync for msm_vidc_platform_data {}
const _: [(); 512] = [(); core::mem::size_of::<msm_vidc_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_platform_data, bw_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_platform_data, bw_tbl_size)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_platform_data, regulator_tbl)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_platform_data, regulator_tbl_size)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_platform_data, pd_tbl)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_platform_data, pd_tbl_size)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_platform_data, opp_tbl)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_platform_data, opp_tbl_size)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_platform_data, clk_tbl)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_platform_data, clk_tbl_size)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_platform_data, clk_rst_tbl)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_platform_data, clk_rst_tbl_size)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_platform_data, subcache_tbl)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_platform_data, subcache_tbl_size)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_vidc_platform_data, context_bank_tbl)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_vidc_platform_data, context_bank_tbl_size)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_vidc_platform_data, freq_tbl)];
const _: [(); 136] = [(); core::mem::offset_of!(msm_vidc_platform_data, freq_tbl_size)];
const _: [(); 144] = [(); core::mem::offset_of!(msm_vidc_platform_data, reg_prst_tbl)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_vidc_platform_data, reg_prst_tbl_size)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_vidc_platform_data, dev_reg_tbl)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_vidc_platform_data, dev_reg_tbl_size)];
const _: [(); 176] = [(); core::mem::offset_of!(msm_vidc_platform_data, ubwc_config)];
const _: [(); 184] = [(); core::mem::offset_of!(msm_vidc_platform_data, fwname)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_vidc_platform_data, pas_id)];
const _: [(); 196] = [(); core::mem::offset_of!(msm_vidc_platform_data, supports_mmrm)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_vidc_platform_data, core_data)];
const _: [(); 208] = [(); core::mem::offset_of!(msm_vidc_platform_data, core_data_size)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_vidc_platform_data, inst_cap_data)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_vidc_platform_data, inst_cap_data_size)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_vidc_platform_data, inst_cap_dependency_data)];
const _: [(); 240] = [(); core::mem::offset_of!(msm_vidc_platform_data, inst_cap_dependency_data_size)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_vidc_platform_data, csc_data)];
const _: [(); 272] = [(); core::mem::offset_of!(msm_vidc_platform_data, efuse_data)];
const _: [(); 280] = [(); core::mem::offset_of!(msm_vidc_platform_data, efuse_data_size)];
const _: [(); 284] = [(); core::mem::offset_of!(msm_vidc_platform_data, sku_version)];
const _: [(); 288] = [(); core::mem::offset_of!(msm_vidc_platform_data, vpu_ver)];
const _: [(); 296] = [(); core::mem::offset_of!(msm_vidc_platform_data, format_data)];
const _: [(); 304] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_avc_tbl)];
const _: [(); 312] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_avc_tbl_size)];
const _: [(); 320] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_hevc_tbl)];
const _: [(); 328] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_hevc_tbl_size)];
const _: [(); 336] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_vp9_tbl)];
const _: [(); 344] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_vp9_tbl_size)];
const _: [(); 352] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_av1_tbl)];
const _: [(); 360] = [(); core::mem::offset_of!(msm_vidc_platform_data, psc_av1_tbl_size)];
const _: [(); 368] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_avc)];
const _: [(); 376] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_size_avc)];
const _: [(); 384] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_hevc)];
const _: [(); 392] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_size_hevc)];
const _: [(); 400] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_vp9)];
const _: [(); 408] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_size_vp9)];
const _: [(); 416] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_av1)];
const _: [(); 424] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_input_prop_size_av1)];
const _: [(); 432] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_avc)];
const _: [(); 440] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_size_avc)];
const _: [(); 448] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_hevc)];
const _: [(); 456] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_size_hevc)];
const _: [(); 464] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_vp9)];
const _: [(); 472] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_size_vp9)];
const _: [(); 480] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_av1)];
const _: [(); 488] = [(); core::mem::offset_of!(msm_vidc_platform_data, dec_output_prop_size_av1)];
const _: [(); 496] = [(); core::mem::offset_of!(msm_vidc_platform_data, msm_vidc_ssr_type)];
const _: [(); 504] = [(); core::mem::offset_of!(msm_vidc_platform_data, msm_vidc_ssr_type_size)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_power {
    pub power_mode: u32, // offset=0
    pub buffer_counter: u32, // offset=4
    pub min_threshold: u32, // offset=8
    pub nom_threshold: u32, // offset=12
    pub max_threshold: u32, // offset=16
    pub dcvs_mode: bool, // offset=20
    _pad_0: [u8; 3],
    pub dcvs_window: u32, // offset=24
    _pad_1: [u8; 4],
    pub min_freq: u64, // offset=32
    pub curr_freq: u64, // offset=40
    pub ddr_bw: u32, // offset=48
    pub sys_cache_bw: u32, // offset=52
    pub dcvs_flags: u32, // offset=56
    pub fw_cr: u32, // offset=60
    pub fw_cf: u32, // offset=64
    pub fw_av1_tile_rows: u32, // offset=68
    pub fw_av1_tile_columns: u32, // offset=72
    _pad_2: [u8; 4],
}
unsafe impl Sync for msm_vidc_power {}
const _: [(); 80] = [(); core::mem::size_of::<msm_vidc_power>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_power>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_power, power_mode)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_power, buffer_counter)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_power, min_threshold)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_power, nom_threshold)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_power, max_threshold)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_power, dcvs_mode)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_power, dcvs_window)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_power, min_freq)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_power, curr_freq)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_power, ddr_bw)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_vidc_power, sys_cache_bw)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_power, dcvs_flags)];
const _: [(); 60] = [(); core::mem::offset_of!(msm_vidc_power, fw_cr)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_power, fw_cf)];
const _: [(); 68] = [(); core::mem::offset_of!(msm_vidc_power, fw_av1_tile_rows)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_power, fw_av1_tile_columns)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_rectangle {
    pub left: u32, // offset=0
    pub top: u32, // offset=4
    pub width: u32, // offset=8
    pub height: u32, // offset=12
}
unsafe impl Sync for msm_vidc_rectangle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_rectangle>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_rectangle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_rectangle, left)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_rectangle, top)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_rectangle, width)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_rectangle, height)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_resources_ops {
    pub init: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=0
    pub reset_bridge: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=8
    pub reset_control_acquire: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=16
    pub reset_control_release: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=24
    pub reset_control_assert: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=32
    pub reset_control_deassert: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=40
    pub gdsc_init: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=48
    pub gdsc_on: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=56
    pub gdsc_off: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=64
    pub gdsc_hw_ctrl: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=72
    pub gdsc_sw_ctrl: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=80
    pub llcc: Option<unsafe extern "C" fn(*mut msm_vidc_core, bool) -> i32>, // offset=88
    pub set_bw: Option<unsafe extern "C" fn(*mut msm_vidc_core, u64, u64) -> i32>, // offset=96
    pub set_clks: Option<unsafe extern "C" fn(*mut msm_vidc_core, u64) -> i32>, // offset=104
    pub clk_disable: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=112
    pub clk_enable: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8) -> i32>, // offset=120
    pub clk_set_flag: Option<unsafe extern "C" fn(*mut msm_vidc_core, *const u8, u32) -> i32>, // offset=128
    pub clk_print_residency_stats: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=136
    pub clk_reset_residency_stats: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=144
    pub clk_update_residency_stats: Option<unsafe extern "C" fn(*mut msm_vidc_core, *mut clock_info, u64) -> i32>, // offset=152
}
unsafe impl Sync for msm_vidc_resources_ops {}
const _: [(); 160] = [(); core::mem::size_of::<msm_vidc_resources_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_resources_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_resources_ops, init)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_resources_ops, reset_bridge)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_resources_ops, reset_control_acquire)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_resources_ops, reset_control_release)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_resources_ops, reset_control_assert)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_resources_ops, reset_control_deassert)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_resources_ops, gdsc_init)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_resources_ops, gdsc_on)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_resources_ops, gdsc_off)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_vidc_resources_ops, gdsc_hw_ctrl)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_vidc_resources_ops, gdsc_sw_ctrl)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_vidc_resources_ops, llcc)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_vidc_resources_ops, set_bw)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_vidc_resources_ops, set_clks)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_disable)];
const _: [(); 120] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_enable)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_set_flag)];
const _: [(); 136] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_print_residency_stats)];
const _: [(); 144] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_reset_residency_stats)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_vidc_resources_ops, clk_update_residency_stats)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_session_ops {
    pub calc_freq: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> u64>, // offset=0
    pub calc_bw: Option<unsafe extern "C" fn(*mut msm_vidc_inst, *mut vidc_bus_vote_data) -> i32>, // offset=8
    pub decide_work_route: Option<unsafe extern "C" fn(*mut msm_vidc_inst) -> i32>, // offset=16
    pub decide_work_mode: Option<unsafe extern "C" fn(*mut msm_vidc_inst) -> i32>, // offset=24
    pub decide_quality_mode: Option<unsafe extern "C" fn(*mut msm_vidc_inst) -> i32>, // offset=32
    pub buffer_size: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=40
    pub min_count: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=48
    pub extra_count: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=56
    pub ring_buf_count: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32) -> i32>, // offset=64
}
unsafe impl Sync for msm_vidc_session_ops {}
const _: [(); 72] = [(); core::mem::size_of::<msm_vidc_session_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_session_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_session_ops, calc_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_session_ops, calc_bw)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_session_ops, decide_work_route)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_session_ops, decide_work_mode)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_session_ops, decide_quality_mode)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_session_ops, buffer_size)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_session_ops, min_count)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_session_ops, extra_count)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_session_ops, ring_buf_count)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_sfr {
    pub buf_size: u32, // offset=0
    pub rg_data: [u8; 1], // offset=4
    _pad_0: [u8; 3],
}
unsafe impl Sync for msm_vidc_sfr {}
const _: [(); 8] = [(); core::mem::size_of::<msm_vidc_sfr>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_sfr>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_sfr, buf_size)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_sfr, rg_data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_sort {
    pub list: list_head, // offset=0
    pub val: i64, // offset=16
}
unsafe impl Sync for msm_vidc_sort {}
const _: [(); 24] = [(); core::mem::size_of::<msm_vidc_sort>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_sort>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_sort, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_sort, val)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_ssr {
    pub ssr_type: u32, // offset=0
    pub sub_client_id: u32, // offset=4
    pub test_addr: u32, // offset=8
}
unsafe impl Sync for msm_vidc_ssr {}
const _: [(); 12] = [(); core::mem::size_of::<msm_vidc_ssr>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_ssr>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_ssr, ssr_type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_ssr, sub_client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_ssr, test_addr)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_stability {
    pub stability_type: u32, // offset=0
    pub sub_client_id: u32, // offset=4
    pub value: u32, // offset=8
}
unsafe impl Sync for msm_vidc_stability {}
const _: [(); 12] = [(); core::mem::size_of::<msm_vidc_stability>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_stability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_stability, stability_type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_stability, sub_client_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_stability, value)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_state_allow {
    pub from: u32, // offset=0
    pub to: u32, // offset=4
    pub allow: u32, // offset=8
}
unsafe impl Sync for msm_vidc_state_allow {}
const _: [(); 12] = [(); core::mem::size_of::<msm_vidc_state_allow>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_state_allow>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_state_allow, from)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_state_allow, to)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_state_allow, allow)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_state_handle {
    pub state: u32, // offset=0
    _pad_0: [u8; 4],
    pub handle: Option<unsafe extern "C" fn(*mut msm_vidc_inst, u32, *mut core::ffi::c_void) -> i32>, // offset=8
}
unsafe impl Sync for msm_vidc_state_handle {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_state_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_state_handle>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_state_handle, state)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_state_handle, handle)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_statistics {
    pub count: debug_buf_count, // offset=0
    pub data_size: u64, // offset=32
    pub time_ms: u64, // offset=40
    pub avg_bw_llcc: u32, // offset=48
    pub avg_bw_ddr: u32, // offset=52
}
unsafe impl Sync for msm_vidc_statistics {}
const _: [(); 56] = [(); core::mem::size_of::<msm_vidc_statistics>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_statistics>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_statistics, count)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_statistics, data_size)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_statistics, time_ms)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_statistics, avg_bw_llcc)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_vidc_statistics, avg_bw_ddr)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_sub_state_allow {
    pub state: u32, // offset=0
    pub allow: u32, // offset=4
    pub sub_state_mask: u32, // offset=8
}
unsafe impl Sync for msm_vidc_sub_state_allow {}
const _: [(); 12] = [(); core::mem::size_of::<msm_vidc_sub_state_allow>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_sub_state_allow>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_sub_state_allow, state)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_sub_state_allow, allow)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_sub_state_allow, sub_state_mask)];

// kernel-abi | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_subscription_params {
    pub bitstream_resolution: u32, // offset=0
    pub crop_offsets: [u32; 2], // offset=4
    pub bit_depth: u32, // offset=12
    pub coded_frames: u32, // offset=16
    pub fw_min_count: u32, // offset=20
    pub pic_order_cnt: u32, // offset=24
    pub color_info: u32, // offset=28
    pub profile: u32, // offset=32
    pub level: u32, // offset=36
    pub tier: u32, // offset=40
    pub av1_film_grain_present: u32, // offset=44
    pub av1_super_block_enabled: u32, // offset=48
    pub max_num_reorder_frames: u32, // offset=52
}
unsafe impl Sync for msm_vidc_subscription_params {}
const _: [(); 56] = [(); core::mem::size_of::<msm_vidc_subscription_params>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_subscription_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_subscription_params, bitstream_resolution)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_subscription_params, crop_offsets)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_subscription_params, bit_depth)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_subscription_params, coded_frames)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_subscription_params, fw_min_count)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_subscription_params, pic_order_cnt)];
const _: [(); 28] = [(); core::mem::offset_of!(msm_vidc_subscription_params, color_info)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_subscription_params, profile)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_vidc_subscription_params, level)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_subscription_params, tier)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_vidc_subscription_params, av1_film_grain_present)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_subscription_params, av1_super_block_enabled)];
const _: [(); 52] = [(); core::mem::offset_of!(msm_vidc_subscription_params, max_num_reorder_frames)];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_synx_fence_data {
    pub client_id: u32, // offset=0
    _pad_0: [u8; 12],
    pub client_flags: u32, // offset=16
    _pad_1: [u8; 4],
    pub queue: msm_vidc_mem, // offset=24
}
unsafe impl Sync for msm_vidc_synx_fence_data {}
const _: [(); 144] = [(); core::mem::size_of::<msm_vidc_synx_fence_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_synx_fence_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_synx_fence_data, client_id)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_synx_fence_data, client_flags)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_synx_fence_data, queue)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_timestamp {
    pub sort: msm_vidc_sort, // offset=0
    pub rank: u64, // offset=24
}
unsafe impl Sync for msm_vidc_timestamp {}
const _: [(); 32] = [(); core::mem::size_of::<msm_vidc_timestamp>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_timestamp>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_timestamp, sort)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_timestamp, rank)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_timestamps {
    pub list: list_head, // offset=0
    pub count: u32, // offset=16
    _pad_0: [u8; 4],
    pub rank: u64, // offset=24
}
unsafe impl Sync for msm_vidc_timestamps {}
const _: [(); 32] = [(); core::mem::size_of::<msm_vidc_timestamps>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_timestamps>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_timestamps, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_timestamps, count)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_timestamps, rank)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_type_size_name {
    pub r#type: u32, // offset=0
    pub size: u32, // offset=4
    pub name: *mut u8, // offset=8
}
unsafe impl Sync for msm_vidc_type_size_name {}
const _: [(); 16] = [(); core::mem::size_of::<msm_vidc_type_size_name>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_type_size_name>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_type_size_name, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_type_size_name, size)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_type_size_name, name)];

// kernel-abi | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_ubwc_config_data {
    pub max_channels: u32, // offset=0
    pub mal_length: u32, // offset=4
    pub highest_bank_bit: u32, // offset=8
    pub bank_swzl_level: u32, // offset=12
    pub bank_swz2_level: u32, // offset=16
    pub bank_swz3_level: u32, // offset=20
    pub bank_spreading: u32, // offset=24
}
unsafe impl Sync for msm_vidc_ubwc_config_data {}
const _: [(); 28] = [(); core::mem::size_of::<msm_vidc_ubwc_config_data>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_vidc_ubwc_config_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, max_channels)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, mal_length)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, highest_bank_bit)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, bank_swzl_level)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, bank_swz2_level)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, bank_swz3_level)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_ubwc_config_data, bank_spreading)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_vidc_venus_ops {
    pub boot_firmware: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=0
    pub raise_interrupt: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=8
    pub clear_interrupt: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=16
    pub prepare_pc: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=24
    pub power_on: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=32
    pub power_off: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=40
    pub watchdog: Option<unsafe extern "C" fn(*mut msm_vidc_core, u32) -> i32>, // offset=48
    pub noc_error_info: Option<unsafe extern "C" fn(*mut msm_vidc_core) -> i32>, // offset=56
    pub switch_gdsc_mode: Option<unsafe extern "C" fn(*mut msm_vidc_core, bool) -> i32>, // offset=64
}
unsafe impl Sync for msm_vidc_venus_ops {}
const _: [(); 72] = [(); core::mem::size_of::<msm_vidc_venus_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_vidc_venus_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_vidc_venus_ops, boot_firmware)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_vidc_venus_ops, raise_interrupt)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_vidc_venus_ops, clear_interrupt)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_vidc_venus_ops, prepare_pc)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_vidc_venus_ops, power_on)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_vidc_venus_ops, power_off)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_vidc_venus_ops, watchdog)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_vidc_venus_ops, noc_error_info)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_vidc_venus_ops, switch_gdsc_mode)];

// kernel-abi | clang sizeof=1248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_video_device {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub vdev: video_device, // offset=8
    pub m2m_dev: *mut v4l2_m2m_dev, // offset=1240
}
unsafe impl Sync for msm_video_device {}
const _: [(); 1248] = [(); core::mem::size_of::<msm_video_device>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_video_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_video_device, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_video_device, vdev)];
const _: [(); 1240] = [(); core::mem::offset_of!(msm_video_device, m2m_dev)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 64],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pd_table {
    pub name: *const u8, // offset=0
}
unsafe impl Sync for pd_table {}
const _: [(); 8] = [(); core::mem::size_of::<pd_table>()];
const _: [(); 8] = [(); core::mem::align_of::<pd_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(pd_table, name)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct power_domain_info {
    pub genpd_dev: *mut device, // offset=0
    pub name: *const u8, // offset=8
}
unsafe impl Sync for power_domain_info {}
const _: [(); 16] = [(); core::mem::size_of::<power_domain_info>()];
const _: [(); 8] = [(); core::mem::align_of::<power_domain_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(power_domain_info, genpd_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(power_domain_info, name)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct profile_data {
    pub start: u64, // offset=0
    pub stop: u64, // offset=8
    pub cumulative: u64, // offset=16
    pub name: [u8; 64], // offset=24
    pub sampling: u32, // offset=88
    _pad_0: [u8; 12],
}
unsafe impl Sync for profile_data {}
const _: [(); 104] = [(); core::mem::size_of::<profile_data>()];
const _: [(); 8] = [(); core::mem::align_of::<profile_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(profile_data, start)];
const _: [(); 8] = [(); core::mem::offset_of!(profile_data, stop)];
const _: [(); 16] = [(); core::mem::offset_of!(profile_data, cumulative)];
const _: [(); 24] = [(); core::mem::offset_of!(profile_data, name)];
const _: [(); 88] = [(); core::mem::offset_of!(profile_data, sampling)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_preset_table {
    pub reg: u32, // offset=0
    pub value: u32, // offset=4
    pub mask: u32, // offset=8
}
unsafe impl Sync for reg_preset_table {}
const _: [(); 12] = [(); core::mem::size_of::<reg_preset_table>()];
const _: [(); 4] = [(); core::mem::align_of::<reg_preset_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_preset_table, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_preset_table, value)];
const _: [(); 8] = [(); core::mem::offset_of!(reg_preset_table, mask)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_info {
    pub regulator: *mut regulator, // offset=0
    pub name: *const u8, // offset=8
    pub hw_power_collapse: bool, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for regulator_info {}
const _: [(); 24] = [(); core::mem::size_of::<regulator_info>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_info, regulator)];
const _: [(); 8] = [(); core::mem::offset_of!(regulator_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(regulator_info, hw_power_collapse)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_table {
    pub name: *const u8, // offset=0
    pub hw_trigger: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for regulator_table {}
const _: [(); 16] = [(); core::mem::size_of::<regulator_table>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(regulator_table, hw_trigger)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_control { _opaque: [u8; 0] }
unsafe impl Sync for reset_control {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_info {
    pub rst: *mut reset_control, // offset=0
    pub name: *const u8, // offset=8
    pub exclusive_release: bool, // offset=16
    _pad_0: [u8; 7],
}
unsafe impl Sync for reset_info {}
const _: [(); 24] = [(); core::mem::size_of::<reset_info>()];
const _: [(); 8] = [(); core::mem::align_of::<reset_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(reset_info, rst)];
const _: [(); 8] = [(); core::mem::offset_of!(reset_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(reset_info, exclusive_release)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 16],
    pub dma_address: u64, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct subcache_info {
    pub subcache: *mut llcc_slice_desc, // offset=0
    pub name: *const u8, // offset=8
    pub llcc_id: u32, // offset=16
    pub isactive: bool, // offset=20
    _pad_0: [u8; 3],
}
unsafe impl Sync for subcache_info {}
const _: [(); 24] = [(); core::mem::size_of::<subcache_info>()];
const _: [(); 8] = [(); core::mem::align_of::<subcache_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(subcache_info, subcache)];
const _: [(); 8] = [(); core::mem::offset_of!(subcache_info, name)];
const _: [(); 16] = [(); core::mem::offset_of!(subcache_info, llcc_id)];
const _: [(); 20] = [(); core::mem::offset_of!(subcache_info, isactive)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct subcache_table {
    pub name: *const u8, // offset=0
    pub llcc_id: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for subcache_table {}
const _: [(); 16] = [(); core::mem::size_of::<subcache_table>()];
const _: [(); 8] = [(); core::mem::align_of::<subcache_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(subcache_table, name)];
const _: [(); 8] = [(); core::mem::offset_of!(subcache_table, llcc_id)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sync_file {
    pub file: *mut file, // offset=0
    _pad_0: [u8; 112],
}
unsafe impl Sync for sync_file {}
const _: [(); 120] = [(); core::mem::size_of::<sync_file>()];
const _: [(); 8] = [(); core::mem::align_of::<sync_file>()];
const _: [(); 0] = [(); core::mem::offset_of!(sync_file, file)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct transfer_char_info {
    pub v4l2_transfer_char: u32, // offset=0
    pub vidc_transfer_char: u32, // offset=4
}
unsafe impl Sync for transfer_char_info {}
const _: [(); 8] = [(); core::mem::size_of::<transfer_char_info>()];
const _: [(); 4] = [(); core::mem::align_of::<transfer_char_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(transfer_char_info, v4l2_transfer_char)];
const _: [(); 4] = [(); core::mem::offset_of!(transfer_char_info, vidc_transfer_char)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tzbsp_memprot {
    pub cp_start: u32, // offset=0
    pub cp_size: u32, // offset=4
    pub cp_nonpixel_start: u32, // offset=8
    pub cp_nonpixel_size: u32, // offset=12
}
unsafe impl Sync for tzbsp_memprot {}
const _: [(); 16] = [(); core::mem::size_of::<tzbsp_memprot>()];
const _: [(); 4] = [(); core::mem::align_of::<tzbsp_memprot>()];
const _: [(); 0] = [(); core::mem::offset_of!(tzbsp_memprot, cp_start)];
const _: [(); 4] = [(); core::mem::offset_of!(tzbsp_memprot, cp_size)];
const _: [(); 8] = [(); core::mem::offset_of!(tzbsp_memprot, cp_nonpixel_start)];
const _: [(); 12] = [(); core::mem::offset_of!(tzbsp_memprot, cp_nonpixel_size)];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_buffer {
    _pad_0: [u8; 4],
    pub r#type: u32, // offset=4
    _pad_1: [u8; 64],
    pub length: u32, // offset=72
    _pad_2: [u8; 12],
}
unsafe impl Sync for v4l2_buffer {}
const _: [(); 88] = [(); core::mem::size_of::<v4l2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_buffer>()];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_buffer, r#type)];
const _: [(); 72] = [(); core::mem::offset_of!(v4l2_buffer, length)];

// kernel-abi | clang sizeof=104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_capability {
    pub driver: [u8; 16], // offset=0
    pub card: [u8; 32], // offset=16
    pub bus_info: [u8; 32], // offset=48
    pub version: u32, // offset=80
    _pad_0: [u8; 8],
    pub reserved: [u32; 3], // offset=92
}
unsafe impl Sync for v4l2_capability {}
const _: [(); 104] = [(); core::mem::size_of::<v4l2_capability>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_capability, driver)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_capability, card)];
const _: [(); 48] = [(); core::mem::offset_of!(v4l2_capability, bus_info)];
const _: [(); 80] = [(); core::mem::offset_of!(v4l2_capability, version)];
const _: [(); 92] = [(); core::mem::offset_of!(v4l2_capability, reserved)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_captureparm {
    pub capability: u32, // offset=0
    _pad_0: [u8; 4],
    pub timeperframe: v4l2_fract, // offset=8
    _pad_1: [u8; 24],
}
unsafe impl Sync for v4l2_captureparm {}
const _: [(); 40] = [(); core::mem::size_of::<v4l2_captureparm>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_captureparm>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_captureparm, capability)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_captureparm, timeperframe)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_create_buffers {
    _pad_0: [u8; 16],
    pub format: v4l2_format, // offset=16
    _pad_1: [u8; 32],
}
unsafe impl Sync for v4l2_create_buffers {}
const _: [(); 256] = [(); core::mem::size_of::<v4l2_create_buffers>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_create_buffers>()];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_create_buffers, format)];

// kernel-abi | clang sizeof=248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_ctrl {
    _pad_0: [u8; 32],
    pub handler: *mut v4l2_ctrl_handler, // offset=32
    _pad_1: [u8; 32],
    pub id: u32, // offset=72
    _pad_2: [u8; 4],
    pub name: *const u8, // offset=80
    pub r#type: u32, // offset=88
    _pad_3: [u8; 4],
    pub minimum: i64, // offset=96
    pub maximum: i64, // offset=104
    pub default_value: i64, // offset=112
    _pad_4: [u8; 32],
    pub step: u64, // offset=152
    _pad_5: [u8; 8],
    pub flags: u64, // offset=168
    pub r#priv: *mut core::ffi::c_void, // offset=176
    _pad_6: [u8; 12],
    pub val: i32, // offset=196
    _pad_7: [u8; 32],
    pub p_new: v4l2_ctrl_ptr, // offset=232
    _pad_8: [u8; 8],
}
unsafe impl Sync for v4l2_ctrl {}
impl v4l2_ctrl {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_menu_skip_mask(this: *mut Self) -> *mut u64 {
        (this as *mut u8).add(152) as *mut u64
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_menu_skip_mask(this: *const Self) -> u64 {
        core::ptr::read_unaligned((this as *const u8).add(152) as *const u64)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_menu_skip_mask(this: *mut Self, __val: u64) {
        core::ptr::write_unaligned((this as *mut u8).add(152) as *mut u64, __val);
    }
}
const _: [(); 248] = [(); core::mem::size_of::<v4l2_ctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl>()];
const _: [(); 32] = [(); core::mem::offset_of!(v4l2_ctrl, handler)];
const _: [(); 72] = [(); core::mem::offset_of!(v4l2_ctrl, id)];
const _: [(); 80] = [(); core::mem::offset_of!(v4l2_ctrl, name)];
const _: [(); 88] = [(); core::mem::offset_of!(v4l2_ctrl, r#type)];
const _: [(); 96] = [(); core::mem::offset_of!(v4l2_ctrl, minimum)];
const _: [(); 104] = [(); core::mem::offset_of!(v4l2_ctrl, maximum)];
const _: [(); 112] = [(); core::mem::offset_of!(v4l2_ctrl, default_value)];
const _: [(); 152] = [(); core::mem::offset_of!(v4l2_ctrl, step)];
const _: [(); 168] = [(); core::mem::offset_of!(v4l2_ctrl, flags)];
const _: [(); 176] = [(); core::mem::offset_of!(v4l2_ctrl, r#priv)];
const _: [(); 196] = [(); core::mem::offset_of!(v4l2_ctrl, val)];
const _: [(); 232] = [(); core::mem::offset_of!(v4l2_ctrl, p_new)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_ctrl_config {
    pub ops: *const v4l2_ctrl_ops, // offset=0
    _pad_0: [u8; 8],
    pub id: u32, // offset=16
    _pad_1: [u8; 4],
    pub name: *const u8, // offset=24
    pub r#type: u32, // offset=32
    _pad_2: [u8; 4],
    pub min: i64, // offset=40
    pub max: i64, // offset=48
    pub step: u64, // offset=56
    pub def: i64, // offset=64
    _pad_3: [u8; 44],
    pub flags: u32, // offset=116
    pub menu_skip_mask: u64, // offset=120
    pub qmenu: *const *const u8, // offset=128
    _pad_4: [u8; 16],
}
unsafe impl Sync for v4l2_ctrl_config {}
const _: [(); 152] = [(); core::mem::size_of::<v4l2_ctrl_config>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_ctrl_config, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_ctrl_config, id)];
const _: [(); 24] = [(); core::mem::offset_of!(v4l2_ctrl_config, name)];
const _: [(); 32] = [(); core::mem::offset_of!(v4l2_ctrl_config, r#type)];
const _: [(); 40] = [(); core::mem::offset_of!(v4l2_ctrl_config, min)];
const _: [(); 48] = [(); core::mem::offset_of!(v4l2_ctrl_config, max)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_ctrl_config, step)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_ctrl_config, def)];
const _: [(); 116] = [(); core::mem::offset_of!(v4l2_ctrl_config, flags)];
const _: [(); 120] = [(); core::mem::offset_of!(v4l2_ctrl_config, menu_skip_mask)];
const _: [(); 128] = [(); core::mem::offset_of!(v4l2_ctrl_config, qmenu)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_ctrl_handler {
    _pad_0: [u8; 100],
    pub error: i32, // offset=100
    _pad_1: [u8; 96],
}
unsafe impl Sync for v4l2_ctrl_handler {}
const _: [(); 200] = [(); core::mem::size_of::<v4l2_ctrl_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl_handler>()];
const _: [(); 100] = [(); core::mem::offset_of!(v4l2_ctrl_handler, error)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_ctrl_ops {
    pub g_volatile_ctrl: Option<unsafe extern "C" fn(*mut v4l2_ctrl) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub s_ctrl: Option<unsafe extern "C" fn(*mut v4l2_ctrl) -> i32>, // offset=16
}
unsafe impl Sync for v4l2_ctrl_ops {}
const _: [(); 24] = [(); core::mem::size_of::<v4l2_ctrl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_ctrl_ops, g_volatile_ctrl)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_ctrl_ops, s_ctrl)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union v4l2_ctrl_ptr {
    pub p_s64: *mut i64,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for v4l2_ctrl_ptr {}
const _: [(); 8] = [(); core::mem::size_of::<v4l2_ctrl_ptr>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ctrl_ptr>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_decoder_cmd {
    pub cmd: u32, // offset=0
    pub flags: u32, // offset=4
    pub stop: __anon_rec_374989e6ea4f, // offset=8
    _pad_0: [u8; 56],
}
unsafe impl Sync for v4l2_decoder_cmd {}
impl v4l2_decoder_cmd {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_start(this: *mut Self) -> *mut __anon_rec_74950dc0ceef {
        (this as *mut u8).add(8) as *mut __anon_rec_74950dc0ceef
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_start(this: *const Self) -> __anon_rec_74950dc0ceef {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const __anon_rec_74950dc0ceef)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_start(this: *mut Self, __val: __anon_rec_74950dc0ceef) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut __anon_rec_74950dc0ceef, __val);
    }
}
const _: [(); 72] = [(); core::mem::size_of::<v4l2_decoder_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_decoder_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_decoder_cmd, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_decoder_cmd, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_decoder_cmd, stop)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_device {
    _pad_0: [u8; 8],
    pub mdev: *mut media_device, // offset=8
    _pad_1: [u8; 104],
}
unsafe impl Sync for v4l2_device {}
const _: [(); 120] = [(); core::mem::size_of::<v4l2_device>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_device>()];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_device, mdev)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_encoder_cmd {
    pub cmd: u32, // offset=0
    pub flags: u32, // offset=4
    _pad_0: [u8; 32],
}
unsafe impl Sync for v4l2_encoder_cmd {}
const _: [(); 40] = [(); core::mem::size_of::<v4l2_encoder_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_encoder_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_encoder_cmd, cmd)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_encoder_cmd, flags)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_event {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub u: __anon_rec_8cf64ca21906, // offset=8
    _pad_1: [u8; 64],
}
unsafe impl Sync for v4l2_event {}
const _: [(); 136] = [(); core::mem::size_of::<v4l2_event>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_event, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_event, u)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_event_src_change {
    pub changes: u32, // offset=0
}
unsafe impl Sync for v4l2_event_src_change {}
const _: [(); 4] = [(); core::mem::size_of::<v4l2_event_src_change>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_event_src_change>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_event_src_change, changes)];

// kernel-abi | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_event_subscription {
    pub r#type: u32, // offset=0
    pub id: u32, // offset=4
    _pad_0: [u8; 24],
}
unsafe impl Sync for v4l2_event_subscription {}
const _: [(); 32] = [(); core::mem::size_of::<v4l2_event_subscription>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_event_subscription>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_event_subscription, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_event_subscription, id)];

// kernel-abi | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_fh {
    _pad_0: [u8; 16],
    pub vdev: *mut video_device, // offset=16
    pub ctrl_handler: *mut v4l2_ctrl_handler, // offset=24
    _pad_1: [u8; 8],
    pub wait: wait_queue_head, // offset=40
    _pad_2: [u8; 64],
    pub m2m_ctx: *mut v4l2_m2m_ctx, // offset=128
}
unsafe impl Sync for v4l2_fh {}
const _: [(); 136] = [(); core::mem::size_of::<v4l2_fh>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_fh>()];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_fh, vdev)];
const _: [(); 24] = [(); core::mem::offset_of!(v4l2_fh, ctrl_handler)];
const _: [(); 40] = [(); core::mem::offset_of!(v4l2_fh, wait)];
const _: [(); 128] = [(); core::mem::offset_of!(v4l2_fh, m2m_ctx)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=24
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=32
    _pad_1: [u8; 16],
    pub open: Option<unsafe extern "C" fn(*mut file) -> i32>, // offset=56
    pub release: Option<unsafe extern "C" fn(*mut file) -> i32>, // offset=64
}
unsafe impl Sync for v4l2_file_operations {}
const _: [(); 72] = [(); core::mem::size_of::<v4l2_file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_file_operations, owner)];
const _: [(); 24] = [(); core::mem::offset_of!(v4l2_file_operations, poll)];
const _: [(); 32] = [(); core::mem::offset_of!(v4l2_file_operations, unlocked_ioctl)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_file_operations, open)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_file_operations, release)];

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_fmtdesc {
    pub index: u32, // offset=0
    pub r#type: u32, // offset=4
    pub flags: u32, // offset=8
    pub description: [u8; 32], // offset=12
    pub pixelformat: u32, // offset=44
    _pad_0: [u8; 4],
    pub reserved: [u32; 3], // offset=52
}
unsafe impl Sync for v4l2_fmtdesc {}
const _: [(); 64] = [(); core::mem::size_of::<v4l2_fmtdesc>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_fmtdesc>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_fmtdesc, index)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_fmtdesc, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_fmtdesc, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_fmtdesc, description)];
const _: [(); 44] = [(); core::mem::offset_of!(v4l2_fmtdesc, pixelformat)];
const _: [(); 52] = [(); core::mem::offset_of!(v4l2_fmtdesc, reserved)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_format {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub fmt: __anon_rec_a928f7c37db2, // offset=8
}
unsafe impl Sync for v4l2_format {}
const _: [(); 208] = [(); core::mem::size_of::<v4l2_format>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_format, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_format, fmt)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_fract {
    pub numerator: u32, // offset=0
    pub denominator: u32, // offset=4
}
unsafe impl Sync for v4l2_fract {}
const _: [(); 8] = [(); core::mem::size_of::<v4l2_fract>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_fract>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_fract, numerator)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_fract, denominator)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_frmival_stepwise {
    pub min: v4l2_fract, // offset=0
    pub max: v4l2_fract, // offset=8
    pub step: v4l2_fract, // offset=16
}
unsafe impl Sync for v4l2_frmival_stepwise {}
const _: [(); 24] = [(); core::mem::size_of::<v4l2_frmival_stepwise>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_frmival_stepwise>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_frmival_stepwise, min)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_frmival_stepwise, max)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_frmival_stepwise, step)];

// kernel-abi | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_frmivalenum {
    pub index: u32, // offset=0
    pub pixel_format: u32, // offset=4
    pub width: u32, // offset=8
    pub height: u32, // offset=12
    pub r#type: u32, // offset=16
    pub stepwise: v4l2_frmival_stepwise, // offset=20
    _pad_0: [u8; 8],
}
unsafe impl Sync for v4l2_frmivalenum {}
const _: [(); 52] = [(); core::mem::size_of::<v4l2_frmivalenum>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_frmivalenum>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_frmivalenum, index)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_frmivalenum, pixel_format)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_frmivalenum, width)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_frmivalenum, height)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_frmivalenum, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(v4l2_frmivalenum, stepwise)];

// kernel-abi | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_frmsize_stepwise {
    pub min_width: u32, // offset=0
    pub max_width: u32, // offset=4
    pub step_width: u32, // offset=8
    pub min_height: u32, // offset=12
    pub max_height: u32, // offset=16
    pub step_height: u32, // offset=20
}
unsafe impl Sync for v4l2_frmsize_stepwise {}
const _: [(); 24] = [(); core::mem::size_of::<v4l2_frmsize_stepwise>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_frmsize_stepwise>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, min_width)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, max_width)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, step_width)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, min_height)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, max_height)];
const _: [(); 20] = [(); core::mem::offset_of!(v4l2_frmsize_stepwise, step_height)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_frmsizeenum {
    pub index: u32, // offset=0
    pub pixel_format: u32, // offset=4
    pub r#type: u32, // offset=8
    pub stepwise: v4l2_frmsize_stepwise, // offset=12
    _pad_0: [u8; 8],
}
unsafe impl Sync for v4l2_frmsizeenum {}
const _: [(); 44] = [(); core::mem::size_of::<v4l2_frmsizeenum>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_frmsizeenum>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_frmsizeenum, index)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_frmsizeenum, pixel_format)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_frmsizeenum, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_frmsizeenum, stepwise)];

// kernel-abi | clang sizeof=936 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_ioctl_ops {
    pub vidioc_querycap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_capability) -> i32>, // offset=0
    pub vidioc_enum_fmt_vid_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_fmtdesc) -> i32>, // offset=8
    _pad_0: [u8; 8],
    pub vidioc_enum_fmt_vid_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_fmtdesc) -> i32>, // offset=24
    _pad_1: [u8; 16],
    pub vidioc_enum_fmt_meta_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_fmtdesc) -> i32>, // offset=48
    pub vidioc_enum_fmt_meta_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_fmtdesc) -> i32>, // offset=56
    pub vidioc_g_fmt_vid_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=64
    _pad_2: [u8; 8],
    pub vidioc_g_fmt_vid_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=80
    _pad_3: [u8; 40],
    pub vidioc_g_fmt_vid_cap_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=128
    pub vidioc_g_fmt_vid_out_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=136
    _pad_4: [u8; 16],
    pub vidioc_g_fmt_meta_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=160
    pub vidioc_g_fmt_meta_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=168
    pub vidioc_s_fmt_vid_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=176
    _pad_5: [u8; 8],
    pub vidioc_s_fmt_vid_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=192
    _pad_6: [u8; 40],
    pub vidioc_s_fmt_vid_cap_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=240
    pub vidioc_s_fmt_vid_out_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=248
    _pad_7: [u8; 16],
    pub vidioc_s_fmt_meta_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=272
    pub vidioc_s_fmt_meta_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=280
    _pad_8: [u8; 64],
    pub vidioc_try_fmt_vid_cap_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=352
    pub vidioc_try_fmt_vid_out_mplane: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=360
    _pad_9: [u8; 16],
    pub vidioc_try_fmt_meta_cap: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=384
    pub vidioc_try_fmt_meta_out: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_format) -> i32>, // offset=392
    pub vidioc_reqbufs: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_requestbuffers) -> i32>, // offset=400
    pub vidioc_querybuf: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_buffer) -> i32>, // offset=408
    pub vidioc_qbuf: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_buffer) -> i32>, // offset=416
    _pad_10: [u8; 8],
    pub vidioc_dqbuf: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_buffer) -> i32>, // offset=432
    pub vidioc_create_bufs: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_create_buffers) -> i32>, // offset=440
    pub vidioc_prepare_buf: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_buffer) -> i32>, // offset=448
    _pad_11: [u8; 32],
    pub vidioc_streamon: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, u32) -> i32>, // offset=488
    pub vidioc_streamoff: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, u32) -> i32>, // offset=496
    _pad_12: [u8; 104],
    pub vidioc_querymenu: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_querymenu) -> i32>, // offset=608
    _pad_13: [u8; 72],
    pub vidioc_g_selection: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_selection) -> i32>, // offset=688
    pub vidioc_s_selection: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_selection) -> i32>, // offset=696
    _pad_14: [u8; 24],
    pub vidioc_encoder_cmd: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_encoder_cmd) -> i32>, // offset=728
    pub vidioc_try_encoder_cmd: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_encoder_cmd) -> i32>, // offset=736
    pub vidioc_decoder_cmd: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_decoder_cmd) -> i32>, // offset=744
    pub vidioc_try_decoder_cmd: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_decoder_cmd) -> i32>, // offset=752
    pub vidioc_g_parm: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_streamparm) -> i32>, // offset=760
    pub vidioc_s_parm: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_streamparm) -> i32>, // offset=768
    _pad_15: [u8; 64],
    pub vidioc_enum_framesizes: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_frmsizeenum) -> i32>, // offset=840
    pub vidioc_enum_frameintervals: Option<unsafe extern "C" fn(*mut file, *mut core::ffi::c_void, *mut v4l2_frmivalenum) -> i32>, // offset=848
    _pad_16: [u8; 56],
    pub vidioc_subscribe_event: Option<unsafe extern "C" fn(*mut v4l2_fh, *const v4l2_event_subscription) -> i32>, // offset=912
    pub vidioc_unsubscribe_event: Option<unsafe extern "C" fn(*mut v4l2_fh, *const v4l2_event_subscription) -> i32>, // offset=920
    _pad_17: [u8; 8],
}
unsafe impl Sync for v4l2_ioctl_ops {}
const _: [(); 936] = [(); core::mem::size_of::<v4l2_ioctl_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_ioctl_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_querycap)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_fmt_vid_cap)];
const _: [(); 24] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_fmt_vid_out)];
const _: [(); 48] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_fmt_meta_cap)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_fmt_meta_out)];
const _: [(); 64] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_vid_cap)];
const _: [(); 80] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_vid_out)];
const _: [(); 128] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_vid_cap_mplane)];
const _: [(); 136] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_vid_out_mplane)];
const _: [(); 160] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_meta_cap)];
const _: [(); 168] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_fmt_meta_out)];
const _: [(); 176] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_vid_cap)];
const _: [(); 192] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_vid_out)];
const _: [(); 240] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_vid_cap_mplane)];
const _: [(); 248] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_vid_out_mplane)];
const _: [(); 272] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_meta_cap)];
const _: [(); 280] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_fmt_meta_out)];
const _: [(); 352] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_fmt_vid_cap_mplane)];
const _: [(); 360] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_fmt_vid_out_mplane)];
const _: [(); 384] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_fmt_meta_cap)];
const _: [(); 392] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_fmt_meta_out)];
const _: [(); 400] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_reqbufs)];
const _: [(); 408] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_querybuf)];
const _: [(); 416] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_qbuf)];
const _: [(); 432] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_dqbuf)];
const _: [(); 440] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_create_bufs)];
const _: [(); 448] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_prepare_buf)];
const _: [(); 488] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_streamon)];
const _: [(); 496] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_streamoff)];
const _: [(); 608] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_querymenu)];
const _: [(); 688] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_selection)];
const _: [(); 696] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_selection)];
const _: [(); 728] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_encoder_cmd)];
const _: [(); 736] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_encoder_cmd)];
const _: [(); 744] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_decoder_cmd)];
const _: [(); 752] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_try_decoder_cmd)];
const _: [(); 760] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_g_parm)];
const _: [(); 768] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_s_parm)];
const _: [(); 840] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_framesizes)];
const _: [(); 848] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_enum_frameintervals)];
const _: [(); 912] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_subscribe_event)];
const _: [(); 920] = [(); core::mem::offset_of!(v4l2_ioctl_ops, vidioc_unsubscribe_event)];

// kernel-abi | clang sizeof=848 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_m2m_ctx {
    _pad_0: [u8; 848],
}
unsafe impl Sync for v4l2_m2m_ctx {}
const _: [(); 848] = [(); core::mem::size_of::<v4l2_m2m_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_m2m_ctx>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_m2m_dev { _opaque: [u8; 0] }
unsafe impl Sync for v4l2_m2m_dev {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_m2m_ops {
    pub device_run: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=0
    _pad_0: [u8; 8],
    pub job_abort: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=16
}
unsafe impl Sync for v4l2_m2m_ops {}
const _: [(); 24] = [(); core::mem::size_of::<v4l2_m2m_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_m2m_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_m2m_ops, device_run)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_m2m_ops, job_abort)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct v4l2_meta_format {
    pub dataformat: u32, // offset=0
    pub buffersize: u32, // offset=4
    _pad_0: [u8; 12],
}
unsafe impl Sync for v4l2_meta_format {}
const _: [(); 20] = [(); core::mem::size_of::<v4l2_meta_format>()];
const _: [(); 1] = [(); core::mem::align_of::<v4l2_meta_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_meta_format, dataformat)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_meta_format, buffersize)];

// kernel-abi | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_outputparm {
    pub capability: u32, // offset=0
    _pad_0: [u8; 4],
    pub timeperframe: v4l2_fract, // offset=8
    _pad_1: [u8; 24],
}
unsafe impl Sync for v4l2_outputparm {}
const _: [(); 40] = [(); core::mem::size_of::<v4l2_outputparm>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_outputparm>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_outputparm, capability)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_outputparm, timeperframe)];

// kernel-abi | clang sizeof=192 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct v4l2_pix_format_mplane {
    pub width: u32, // offset=0
    pub height: u32, // offset=4
    pub pixelformat: u32, // offset=8
    pub field: u32, // offset=12
    pub colorspace: u32, // offset=16
    pub plane_fmt: [v4l2_plane_pix_format; 8], // offset=20
    pub num_planes: u8, // offset=180
    _pad_0: [u8; 1],
    pub ycbcr_enc: u8, // offset=182
    pub quantization: u8, // offset=183
    pub xfer_func: u8, // offset=184
    pub reserved: [u8; 7], // offset=185
}
unsafe impl Sync for v4l2_pix_format_mplane {}
const _: [(); 192] = [(); core::mem::size_of::<v4l2_pix_format_mplane>()];
const _: [(); 1] = [(); core::mem::align_of::<v4l2_pix_format_mplane>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, width)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, height)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, pixelformat)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, field)];
const _: [(); 16] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, colorspace)];
const _: [(); 20] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, plane_fmt)];
const _: [(); 180] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, num_planes)];
const _: [(); 182] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, ycbcr_enc)];
const _: [(); 183] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, quantization)];
const _: [(); 184] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, xfer_func)];
const _: [(); 185] = [(); core::mem::offset_of!(v4l2_pix_format_mplane, reserved)];

// kernel-abi | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct v4l2_plane_pix_format {
    pub sizeimage: u32, // offset=0
    pub bytesperline: u32, // offset=4
    _pad_0: [u8; 12],
}
unsafe impl Sync for v4l2_plane_pix_format {}
const _: [(); 20] = [(); core::mem::size_of::<v4l2_plane_pix_format>()];
const _: [(); 1] = [(); core::mem::align_of::<v4l2_plane_pix_format>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_plane_pix_format, sizeimage)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_plane_pix_format, bytesperline)];

// kernel-abi | clang sizeof=68 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_queryctrl {
    pub id: u32, // offset=0
    _pad_0: [u8; 36],
    pub minimum: i32, // offset=40
    pub maximum: i32, // offset=44
    pub step: i32, // offset=48
    pub default_value: i32, // offset=52
    pub flags: u32, // offset=56
    _pad_1: [u8; 8],
}
unsafe impl Sync for v4l2_queryctrl {}
const _: [(); 68] = [(); core::mem::size_of::<v4l2_queryctrl>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_queryctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_queryctrl, id)];
const _: [(); 40] = [(); core::mem::offset_of!(v4l2_queryctrl, minimum)];
const _: [(); 44] = [(); core::mem::offset_of!(v4l2_queryctrl, maximum)];
const _: [(); 48] = [(); core::mem::offset_of!(v4l2_queryctrl, step)];
const _: [(); 52] = [(); core::mem::offset_of!(v4l2_queryctrl, default_value)];
const _: [(); 56] = [(); core::mem::offset_of!(v4l2_queryctrl, flags)];

// kernel-abi | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct v4l2_querymenu {
    pub id: u32, // offset=0
    pub index: u32, // offset=4
    _pad_0: [u8; 36],
}
unsafe impl Sync for v4l2_querymenu {}
const _: [(); 44] = [(); core::mem::size_of::<v4l2_querymenu>()];
const _: [(); 1] = [(); core::mem::align_of::<v4l2_querymenu>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_querymenu, id)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_querymenu, index)];

// kernel-abi | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_rect {
    pub left: i32, // offset=0
    pub top: i32, // offset=4
    pub width: u32, // offset=8
    pub height: u32, // offset=12
}
unsafe impl Sync for v4l2_rect {}
const _: [(); 16] = [(); core::mem::size_of::<v4l2_rect>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_rect>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_rect, left)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_rect, top)];
const _: [(); 8] = [(); core::mem::offset_of!(v4l2_rect, width)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_rect, height)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_requestbuffers {
    _pad_0: [u8; 4],
    pub r#type: u32, // offset=4
    _pad_1: [u8; 12],
}
unsafe impl Sync for v4l2_requestbuffers {}
const _: [(); 20] = [(); core::mem::size_of::<v4l2_requestbuffers>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_requestbuffers>()];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_requestbuffers, r#type)];

// kernel-abi | clang sizeof=64 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_selection {
    pub r#type: u32, // offset=0
    pub target: u32, // offset=4
    _pad_0: [u8; 4],
    pub r: v4l2_rect, // offset=12
    _pad_1: [u8; 36],
}
unsafe impl Sync for v4l2_selection {}
const _: [(); 64] = [(); core::mem::size_of::<v4l2_selection>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_selection>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_selection, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_selection, target)];
const _: [(); 12] = [(); core::mem::offset_of!(v4l2_selection, r)];

// kernel-abi | clang sizeof=204 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct v4l2_streamparm {
    pub r#type: u32, // offset=0
    pub parm: __anon_rec_3dc4e2aaf5d2, // offset=4
}
unsafe impl Sync for v4l2_streamparm {}
const _: [(); 204] = [(); core::mem::size_of::<v4l2_streamparm>()];
const _: [(); 4] = [(); core::mem::align_of::<v4l2_streamparm>()];
const _: [(); 0] = [(); core::mem::offset_of!(v4l2_streamparm, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(v4l2_streamparm, parm)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct v4l2_subscribed_event_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for v4l2_subscribed_event_ops {}
const _: [(); 32] = [(); core::mem::size_of::<v4l2_subscribed_event_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<v4l2_subscribed_event_ops>()];

// kernel-abi | clang sizeof=584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vb2_buffer {
    pub vb2_queue: *mut vb2_queue, // offset=0
    pub index: u32, // offset=8
    pub r#type: u32, // offset=12
    _pad_0: [u8; 8],
    pub timestamp: u64, // offset=24
    _pad_1: [u8; 8],
    pub req_obj: media_request_object, // offset=40
    pub state: u32, // offset=96
    _pad_2: [u8; 4],
    pub planes: [vb2_plane; 8], // offset=104
    pub queued_entry: list_head, // offset=552
    _pad_3: [u8; 16],
}
unsafe impl Sync for vb2_buffer {}
const _: [(); 584] = [(); core::mem::size_of::<vb2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(vb2_buffer, vb2_queue)];
const _: [(); 8] = [(); core::mem::offset_of!(vb2_buffer, index)];
const _: [(); 12] = [(); core::mem::offset_of!(vb2_buffer, r#type)];
const _: [(); 24] = [(); core::mem::offset_of!(vb2_buffer, timestamp)];
const _: [(); 40] = [(); core::mem::offset_of!(vb2_buffer, req_obj)];
const _: [(); 96] = [(); core::mem::offset_of!(vb2_buffer, state)];
const _: [(); 104] = [(); core::mem::offset_of!(vb2_buffer, planes)];
const _: [(); 552] = [(); core::mem::offset_of!(vb2_buffer, queued_entry)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vb2_mem_ops {
    pub alloc: Option<unsafe extern "C" fn(*mut vb2_buffer, *mut device, u64) -> *mut core::ffi::c_void>, // offset=0
    pub put: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=8
    _pad_0: [u8; 40],
    pub attach_dmabuf: Option<unsafe extern "C" fn(*mut vb2_buffer, *mut device, *mut dma_buf, u64) -> *mut core::ffi::c_void>, // offset=56
    pub detach_dmabuf: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=64
    pub map_dmabuf: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=72
    pub unmap_dmabuf: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=80
    _pad_1: [u8; 24],
    pub mmap: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut vm_area_struct) -> i32>, // offset=112
}
unsafe impl Sync for vb2_mem_ops {}
const _: [(); 120] = [(); core::mem::size_of::<vb2_mem_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_mem_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(vb2_mem_ops, alloc)];
const _: [(); 8] = [(); core::mem::offset_of!(vb2_mem_ops, put)];
const _: [(); 56] = [(); core::mem::offset_of!(vb2_mem_ops, attach_dmabuf)];
const _: [(); 64] = [(); core::mem::offset_of!(vb2_mem_ops, detach_dmabuf)];
const _: [(); 72] = [(); core::mem::offset_of!(vb2_mem_ops, map_dmabuf)];
const _: [(); 80] = [(); core::mem::offset_of!(vb2_mem_ops, unmap_dmabuf)];
const _: [(); 112] = [(); core::mem::offset_of!(vb2_mem_ops, mmap)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vb2_ops {
    pub queue_setup: Option<unsafe extern "C" fn(*mut vb2_queue, *mut u32, *mut u32, *mut u32, *mut *mut device) -> i32>, // offset=0
    pub buf_out_validate: Option<unsafe extern "C" fn(*mut vb2_buffer) -> i32>, // offset=8
    _pad_0: [u8; 40],
    pub start_streaming: Option<unsafe extern "C" fn(*mut vb2_queue, u32) -> i32>, // offset=56
    pub stop_streaming: Option<unsafe extern "C" fn(*mut vb2_queue)>, // offset=64
    _pad_1: [u8; 8],
    pub buf_queue: Option<unsafe extern "C" fn(*mut vb2_buffer)>, // offset=80
    pub buf_request_complete: Option<unsafe extern "C" fn(*mut vb2_buffer)>, // offset=88
}
unsafe impl Sync for vb2_ops {}
const _: [(); 96] = [(); core::mem::size_of::<vb2_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(vb2_ops, queue_setup)];
const _: [(); 8] = [(); core::mem::offset_of!(vb2_ops, buf_out_validate)];
const _: [(); 56] = [(); core::mem::offset_of!(vb2_ops, start_streaming)];
const _: [(); 64] = [(); core::mem::offset_of!(vb2_ops, stop_streaming)];
const _: [(); 80] = [(); core::mem::offset_of!(vb2_ops, buf_queue)];
const _: [(); 88] = [(); core::mem::offset_of!(vb2_ops, buf_request_complete)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vb2_plane {
    _pad_0: [u8; 24],
    pub bytesused: u32, // offset=24
    pub length: u32, // offset=28
    _pad_1: [u8; 8],
    pub m: __anon_rec_2703abc5bdfe, // offset=40
    pub data_offset: u32, // offset=48
    _pad_2: [u8; 4],
}
unsafe impl Sync for vb2_plane {}
const _: [(); 56] = [(); core::mem::size_of::<vb2_plane>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_plane>()];
const _: [(); 24] = [(); core::mem::offset_of!(vb2_plane, bytesused)];
const _: [(); 28] = [(); core::mem::offset_of!(vb2_plane, length)];
const _: [(); 40] = [(); core::mem::offset_of!(vb2_plane, m)];
const _: [(); 48] = [(); core::mem::offset_of!(vb2_plane, data_offset)];

// kernel-abi | clang sizeof=352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vb2_queue {
    pub r#type: u32, // offset=0
    pub io_modes: u32, // offset=4
    pub dev: *mut device, // offset=8
    _pad_0: [u8; 16],
    pub lock: *mut mutex, // offset=32
    _pad_1: [u8; 8],
    pub ops: *const vb2_ops, // offset=48
    pub mem_ops: *const vb2_mem_ops, // offset=56
    _pad_2: [u8; 8],
    pub drv_priv: *mut core::ffi::c_void, // offset=72
    _pad_3: [u8; 8],
    pub timestamp_flags: u32, // offset=88
    _pad_4: [u8; 132],
    pub queued_list: list_head, // offset=224
    _pad_5: [u8; 8],
    pub done_list: list_head, // offset=248
    pub done_lock: spinlock, // offset=264
    _pad_6: [u8; 4],
    pub done_wq: wait_queue_head, // offset=272
    _pad_7: [u8; 56],
}
unsafe impl Sync for vb2_queue {}
impl vb2_queue {
    #[inline(always)]
    pub const unsafe fn __bf_get_copy_timestamp(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(297);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_copy_timestamp(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(297);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_streaming(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(296);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_streaming(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(296);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_supports_requests(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_supports_requests(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(24);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 352] = [(); core::mem::size_of::<vb2_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(vb2_queue, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(vb2_queue, io_modes)];
const _: [(); 8] = [(); core::mem::offset_of!(vb2_queue, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(vb2_queue, lock)];
const _: [(); 48] = [(); core::mem::offset_of!(vb2_queue, ops)];
const _: [(); 56] = [(); core::mem::offset_of!(vb2_queue, mem_ops)];
const _: [(); 72] = [(); core::mem::offset_of!(vb2_queue, drv_priv)];
const _: [(); 88] = [(); core::mem::offset_of!(vb2_queue, timestamp_flags)];
const _: [(); 224] = [(); core::mem::offset_of!(vb2_queue, queued_list)];
const _: [(); 248] = [(); core::mem::offset_of!(vb2_queue, done_list)];
const _: [(); 264] = [(); core::mem::offset_of!(vb2_queue, done_lock)];
const _: [(); 272] = [(); core::mem::offset_of!(vb2_queue, done_wq)];

// kernel-abi | clang sizeof=1072 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vb2_v4l2_buffer {
    _pad_0: [u8; 584],
    pub flags: u32, // offset=584
    pub field: u32, // offset=588
    _pad_1: [u8; 480],
}
unsafe impl Sync for vb2_v4l2_buffer {}
const _: [(); 1072] = [(); core::mem::size_of::<vb2_v4l2_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<vb2_v4l2_buffer>()];
const _: [(); 584] = [(); core::mem::offset_of!(vb2_v4l2_buffer, flags)];
const _: [(); 588] = [(); core::mem::offset_of!(vb2_v4l2_buffer, field)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vidc_bus_vote_data {
    pub domain: u32, // offset=0
    pub codec: u32, // offset=4
    pub power_mode: u32, // offset=8
    pub color_formats: [u32; 2], // offset=12
    pub num_formats: i32, // offset=20
    pub input_height: i32, // offset=24
    pub input_width: i32, // offset=28
    pub bitrate: i32, // offset=32
    pub output_height: i32, // offset=36
    pub output_width: i32, // offset=40
    pub rotation: i32, // offset=44
    pub compression_ratio: i32, // offset=48
    pub complexity_factor: i32, // offset=52
    pub input_cr: i32, // offset=56
    pub lcu_size: u32, // offset=60
    pub fps: u32, // offset=64
    pub work_mode: u32, // offset=68
    pub use_sys_cache: bool, // offset=72
    pub b_frames_enabled: bool, // offset=73
    _pad_0: [u8; 6],
    pub calc_bw_ddr: u64, // offset=80
    pub calc_bw_llcc: u64, // offset=88
    pub num_vpp_pipes: u32, // offset=96
    pub vpss_preprocessing_enabled: bool, // offset=100
    _pad_1: [u8; 3],
}
unsafe impl Sync for vidc_bus_vote_data {}
const _: [(); 104] = [(); core::mem::size_of::<vidc_bus_vote_data>()];
const _: [(); 8] = [(); core::mem::align_of::<vidc_bus_vote_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(vidc_bus_vote_data, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(vidc_bus_vote_data, codec)];
const _: [(); 8] = [(); core::mem::offset_of!(vidc_bus_vote_data, power_mode)];
const _: [(); 12] = [(); core::mem::offset_of!(vidc_bus_vote_data, color_formats)];
const _: [(); 20] = [(); core::mem::offset_of!(vidc_bus_vote_data, num_formats)];
const _: [(); 24] = [(); core::mem::offset_of!(vidc_bus_vote_data, input_height)];
const _: [(); 28] = [(); core::mem::offset_of!(vidc_bus_vote_data, input_width)];
const _: [(); 32] = [(); core::mem::offset_of!(vidc_bus_vote_data, bitrate)];
const _: [(); 36] = [(); core::mem::offset_of!(vidc_bus_vote_data, output_height)];
const _: [(); 40] = [(); core::mem::offset_of!(vidc_bus_vote_data, output_width)];
const _: [(); 44] = [(); core::mem::offset_of!(vidc_bus_vote_data, rotation)];
const _: [(); 48] = [(); core::mem::offset_of!(vidc_bus_vote_data, compression_ratio)];
const _: [(); 52] = [(); core::mem::offset_of!(vidc_bus_vote_data, complexity_factor)];
const _: [(); 56] = [(); core::mem::offset_of!(vidc_bus_vote_data, input_cr)];
const _: [(); 60] = [(); core::mem::offset_of!(vidc_bus_vote_data, lcu_size)];
const _: [(); 64] = [(); core::mem::offset_of!(vidc_bus_vote_data, fps)];
const _: [(); 68] = [(); core::mem::offset_of!(vidc_bus_vote_data, work_mode)];
const _: [(); 72] = [(); core::mem::offset_of!(vidc_bus_vote_data, use_sys_cache)];
const _: [(); 73] = [(); core::mem::offset_of!(vidc_bus_vote_data, b_frames_enabled)];
const _: [(); 80] = [(); core::mem::offset_of!(vidc_bus_vote_data, calc_bw_ddr)];
const _: [(); 88] = [(); core::mem::offset_of!(vidc_bus_vote_data, calc_bw_llcc)];
const _: [(); 96] = [(); core::mem::offset_of!(vidc_bus_vote_data, num_vpp_pipes)];
const _: [(); 100] = [(); core::mem::offset_of!(vidc_bus_vote_data, vpss_preprocessing_enabled)];

// kernel-abi | clang sizeof=1232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct video_device {
    _pad_0: [u8; 168],
    pub fops: *const v4l2_file_operations, // offset=168
    pub device_caps: u32, // offset=176
    _pad_1: [u8; 836],
    pub v4l2_dev: *mut v4l2_device, // offset=1016
    _pad_2: [u8; 100],
    pub vfl_dir: u32, // offset=1124
    _pad_3: [u8; 56],
    pub release: Option<unsafe extern "C" fn(*mut video_device)>, // offset=1184
    pub ioctl_ops: *const v4l2_ioctl_ops, // offset=1192
    _pad_4: [u8; 32],
}
unsafe impl Sync for video_device {}
const _: [(); 1232] = [(); core::mem::size_of::<video_device>()];
const _: [(); 8] = [(); core::mem::align_of::<video_device>()];
const _: [(); 168] = [(); core::mem::offset_of!(video_device, fops)];
const _: [(); 176] = [(); core::mem::offset_of!(video_device, device_caps)];
const _: [(); 1016] = [(); core::mem::offset_of!(video_device, v4l2_dev)];
const _: [(); 1124] = [(); core::mem::offset_of!(video_device, vfl_dir)];
const _: [(); 1184] = [(); core::mem::offset_of!(video_device, release)];
const _: [(); 1192] = [(); core::mem::offset_of!(video_device, ioctl_ops)];

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    _pad_0: [u8; 192],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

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

pub type hfi_ctrl_status_type = u32;
pub type hfi_qtbl_status_type = u32;
