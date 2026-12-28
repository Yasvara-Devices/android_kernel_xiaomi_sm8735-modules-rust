// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum action_stage
pub const CVP_ON_INIT: u32 = 0 as u32;
pub const CVP_ON_USE: u32 = 1 as u32;
pub const CVP_ON_INVALID: u32 = 2 as u32;

// enum buf_map_type
pub const MAP_PERSIST: u32 = 1 as u32;
pub const UNMAP_PERSIST: u32 = 2 as u32;
pub const MAP_FRAME: u32 = 3 as u32;
pub const MAP_INVALID: u32 = 4 as u32;

// enum buffer_owner
pub const DRIVER: u32 = 0 as u32;
pub const CLIENT: u32 = 1 as u32;
pub const DSP: u32 = 2 as u32;
pub const MAX_OWNER: u32 = 3 as u32;

// enum clock_properties
pub const CLOCK_PROP_HAS_SCALING: u32 = 1 as u32;
pub const CLOCK_PROP_HAS_MEM_RETENTION: u32 = 2 as u32;

// enum cvp_core_state
pub const CVP_CORE_UNINIT: u32 = 0 as u32;
pub const CVP_CORE_INIT: u32 = 1 as u32;
pub const CVP_CORE_INIT_DONE: u32 = 2 as u32;

// enum cvp_dump_type
pub const CVP_QUEUE_DUMP: u32 = 0 as u32;
pub const CVP_DBG_DUMP: u32 = 1 as u32;
pub const CVP_MAX_DUMP: u32 = 2 as u32;

// enum cvp_event_t
pub const CVP_NO_EVENT: u32 = 0 as u32;
pub const EVA_EVENT: u32 = 1 as u32;
pub const CVP_SYS_ERROR_EVENT: u32 = 2 as u32;
pub const CVP_MAX_CLIENTS_EVENT: u32 = 3 as u32;
pub const CVP_HW_UNSUPPORTED_EVENT: u32 = 4 as u32;
pub const CVP_INVALID_EVENT: u32 = 5 as u32;
pub const CVP_DUMP_EVENT: u32 = 6 as u32;

// enum cvp_irq_state
pub const CVP_IRQ_CLEAR: u32 = 1 as u32;
pub const CVP_IRQ_ACCEPTED: u32 = 2 as u32;
pub const CVP_IRQ_PROCESSED: u32 = 3 as u32;

// enum cvp_msg_prio
pub const CVP_ERR: u32 = 1 as u32;
pub const CVP_WARN: u32 = 2 as u32;
pub const CVP_INFO: u32 = 4 as u32;
pub const CVP_CMD: u32 = 8 as u32;
pub const CVP_PROF: u32 = 16 as u32;
pub const CVP_PKT: u32 = 32 as u32;
pub const CVP_MEM: u32 = 64 as u32;
pub const CVP_SYNX: u32 = 128 as u32;
pub const CVP_CORE: u32 = 256 as u32;
pub const CVP_REG: u32 = 512 as u32;
pub const CVP_PWR: u32 = 1024 as u32;
pub const CVP_DSP: u32 = 2048 as u32;
pub const CVP_FW: u32 = 4096 as u32;
pub const CVP_SESS: u32 = 8192 as u32;
pub const CVP_HFI: u32 = 16384 as u32;
pub const CVP_VM: u32 = 32768 as u32;
pub const CVP_TRACE: u32 = 65536 as u32;
pub const CVP_DBG: u32 = 61416 as u32;

// enum cvp_resource_id
pub const CVP_RESOURCE_NONE: u32 = 0 as u32;
pub const CVP_RESOURCE_SYSCACHE: u32 = 1 as u32;
pub const CVP_UNUSED_RESOURCE: u32 = 268435456 as u32;

// enum cvp_session_errorcode
pub const NO_ERROR: u32 = 0 as u32;
pub const EVA_SYS_ERROR: u32 = 1 as u32;
pub const EVA_SESSION_ERROR: u32 = 2 as u32;
pub const EVA_SECURE_SESSION_ERROR: u32 = 3 as u32;
pub const EVA_SESSION_TIMEOUT: u32 = 4 as u32;

// enum cvp_session_state
pub const SESSION_NORMAL: u32 = 0 as u32;
pub const SESSION_ERROR: u32 = 1 as u32;
pub const SECURE_SESSION_ERROR: u32 = 2 as u32;

// enum cvp_status
pub const CVP_ERR_NONE: u32 = 0 as u32;
pub const CVP_ERR_FAIL: u32 = 2147483648 as u32;
pub const CVP_ERR_ALLOC_FAIL: u32 = 2147483649 as u32;
pub const CVP_ERR_ILLEGAL_OP: u32 = 2147483650 as u32;
pub const CVP_ERR_BAD_PARAM: u32 = 2147483651 as u32;
pub const CVP_ERR_BAD_HANDLE: u32 = 2147483652 as u32;
pub const CVP_ERR_NOT_SUPPORTED: u32 = 2147483653 as u32;
pub const CVP_ERR_BAD_STATE: u32 = 2147483654 as u32;
pub const CVP_ERR_MAX_CLIENTS: u32 = 2147483655 as u32;
pub const CVP_ERR_IFRAME_EXPECTED: u32 = 2147483656 as u32;
pub const CVP_ERR_HW_FATAL: u32 = 2147483657 as u32;
pub const CVP_ERR_BITSTREAM_ERR: u32 = 2147483658 as u32;
pub const CVP_ERR_INDEX_NOMORE: u32 = 2147483659 as u32;
pub const CVP_ERR_SEQHDR_PARSE_FAIL: u32 = 2147483660 as u32;
pub const CVP_ERR_INSUFFICIENT_BUFFER: u32 = 2147483661 as u32;
pub const CVP_ERR_BAD_POWER_STATE: u32 = 2147483662 as u32;
pub const CVP_ERR_NO_VALID_SESSION: u32 = 2147483663 as u32;
pub const CVP_ERR_TIMEOUT: u32 = 2147483664 as u32;
pub const CVP_ERR_CMDQFULL: u32 = 2147483665 as u32;
pub const CVP_ERR_START_CODE_NOT_FOUND: u32 = 2147483666 as u32;
pub const CVP_ERR_NOC_ERROR: u32 = 2147483667 as u32;
pub const CVP_ERR_CLIENT_PRESENT: u32 = 2415919105 as u32;
pub const CVP_ERR_CLIENT_FATAL: u32 = 2415919106 as u32;
pub const CVP_ERR_CMD_QUEUE_FULL: u32 = 2415919107 as u32;
pub const CVP_ERR_UNUSED: u32 = 268435456 as u32;

// enum cvp_synx_type
pub const CVP_UINIT_SYNX: u32 = 0 as u32;
pub const CVP_INPUT_SYNX: u32 = 1 as u32;
pub const CVP_OUTPUT_SYNX: u32 = 2 as u32;
pub const CVP_INVALID_SYNX: u32 = 3 as u32;

// enum cvp_vm_id
pub const VM_PRIMARY: u32 = 1 as u32;
pub const VM_TRUSTED: u32 = 2 as u32;
pub const VM_INVALID: u32 = 3 as u32;

// enum cvp_vm_state
pub const VM_STATE_INIT: u32 = 1 as u32;
pub const VM_STATE_ACTIVE: u32 = 2 as u32;
pub const VM_STATE_ERROR: u32 = 3 as u32;
pub const VM_STATE_INVALID: u32 = 4 as u32;

// enum dev_pm_qos_req_type
pub const DEV_PM_QOS_RESUME_LATENCY: u32 = 1 as u32;
pub const DEV_PM_QOS_LATENCY_TOLERANCE: u32 = 2 as u32;
pub const DEV_PM_QOS_MIN_FREQUENCY: u32 = 3 as u32;
pub const DEV_PM_QOS_MAX_FREQUENCY: u32 = 4 as u32;
pub const DEV_PM_QOS_FLAGS: u32 = 5 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum enter_noc_lpi_caller
pub const IRIS_POWER_ON: u32 = 1 as u32;
pub const POWER_OFF_CORE: u32 = 2 as u32;
pub const POWER_OFF_CNTRL: u32 = 3 as u32;

// enum fastrpc_driver_invoke_nums
pub const FASTRPC_DEV_MAP_DMA: u32 = 1 as u32;
pub const FASTRPC_DEV_UNMAP_DMA: u32 = 2 as u32;
pub const FASTRPC_DEV_GET_HLOS_PID: u32 = 3 as u32;

// enum fastrpc_driver_status
pub const FASTRPC_PROC_DOWN: u32 = 0 as u32;

// enum gh_vm_names
pub const GH_SELF_VM: u32 = 0 as u32;
pub const GH_PRIMARY_VM: u32 = 1 as u32;
pub const GH_TRUSTED_VM: u32 = 2 as u32;
pub const GH_CPUSYS_VM: u32 = 3 as u32;
pub const GH_OEM_VM: u32 = 4 as u32;
pub const GH_VM_MAX: u32 = 5 as u32;

// enum hal_command_response
pub const HAL_NO_RESP: u32 = 0 as u32;
pub const HAL_SYS_INIT_DONE: u32 = 1 as u32;
pub const HAL_SYS_SET_RESOURCE_DONE: u32 = 2 as u32;
pub const HAL_SYS_RELEASE_RESOURCE_DONE: u32 = 3 as u32;
pub const HAL_SYS_PING_ACK_DONE: u32 = 4 as u32;
pub const HAL_SYS_PC_PREP_DONE: u32 = 5 as u32;
pub const HAL_SYS_IDLE: u32 = 6 as u32;
pub const HAL_SYS_DEBUG: u32 = 7 as u32;
pub const HAL_SYS_WATCHDOG_TIMEOUT: u32 = 8 as u32;
pub const HAL_SYS_ERROR: u32 = 9 as u32;
pub const HAL_SESSION_EVENT_CHANGE: u32 = 10 as u32;
pub const HAL_SESSION_INIT_DONE: u32 = 11 as u32;
pub const HAL_SESSION_END_DONE: u32 = 12 as u32;
pub const HAL_SESSION_SET_BUFFER_DONE: u32 = 13 as u32;
pub const HAL_SESSION_ABORT_DONE: u32 = 14 as u32;
pub const HAL_SESSION_START_DONE: u32 = 15 as u32;
pub const HAL_SESSION_STOP_DONE: u32 = 16 as u32;
pub const HAL_SESSION_CVP_OPERATION_CONFIG: u32 = 17 as u32;
pub const HAL_SESSION_FLUSH_DONE: u32 = 18 as u32;
pub const HAL_SESSION_SUSPEND_DONE: u32 = 19 as u32;
pub const HAL_SESSION_RESUME_DONE: u32 = 20 as u32;
pub const HAL_SESSION_SET_PROP_DONE: u32 = 21 as u32;
pub const HAL_SESSION_GET_PROP_DONE: u32 = 22 as u32;
pub const HAL_SESSION_RELEASE_BUFFER_DONE: u32 = 23 as u32;
pub const HAL_SESSION_REGISTER_BUFFER_DONE: u32 = 24 as u32;
pub const HAL_SESSION_UNREGISTER_BUFFER_DONE: u32 = 25 as u32;
pub const HAL_SESSION_RELEASE_RESOURCE_DONE: u32 = 26 as u32;
pub const HAL_SESSION_PROPERTY_INFO: u32 = 27 as u32;
pub const HAL_SESSION_DUMP_NOTIFY: u32 = 28 as u32;
pub const HAL_SESSION_ERROR: u32 = 29 as u32;
pub const HAL_RESPONSE_UNUSED: u32 = 268435456 as u32;

// enum hal_ssr_trigger_type
pub const SSR_ERR_FATAL: u32 = 1 as u32;
pub const SSR_SW_DIV_BY_ZERO: u32 = 2 as u32;
pub const SSR_HW_WDOG_IRQ: u32 = 3 as u32;
pub const SSR_SESSION_ABORT: u32 = 4 as u32;
pub const SSR_SESSION_ERROR: u32 = 5 as u32;
pub const SSR_FW_SMMU_FAULT: u32 = 6 as u32;
pub const SSR_CORE_SMMU_FAULT: u32 = 7 as u32;
pub const SSR_SESSION_TIMEOUT: u32 = 8 as u32;

// enum hfi_hw_thread
pub const HFI_HW_FDU: u32 = 0 as u32;
pub const HFI_HW_MPU: u32 = 1 as u32;
pub const HFI_HW_OD: u32 = 2 as u32;
pub const HFI_HW_ICA: u32 = 3 as u32;
pub const HFI_HW_VADL: u32 = 4 as u32;
pub const HFI_HW_TOF: u32 = 5 as u32;
pub const HFI_HW_RGE: u32 = 6 as u32;
pub const HFI_HW_XRA: u32 = 7 as u32;
pub const HFI_HW_LSR: u32 = 8 as u32;
pub const HFI_MAX_HW_THREADS: u32 = 9 as u32;

// enum hfi_packetization_type
pub const HFI_PACKETIZATION_4XX: u32 = 0 as u32;

// enum instance_state
pub const MSM_CVP_CORE_UNINIT_DONE: u32 = 1 as u32;
pub const MSM_CVP_CORE_INIT: u32 = 2 as u32;
pub const MSM_CVP_CORE_INIT_DONE: u32 = 3 as u32;
pub const MSM_CVP_OPEN: u32 = 4 as u32;
pub const MSM_CVP_OPEN_DONE: u32 = 5 as u32;
pub const MSM_CVP_CLOSE: u32 = 6 as u32;
pub const MSM_CVP_CLOSE_DONE: u32 = 7 as u32;
pub const MSM_CVP_CORE_UNINIT: u32 = 8 as u32;
pub const MSM_CVP_CORE_INVALID: u32 = 9 as u32;

// enum iommu_domain_cookie_type
pub const IOMMU_COOKIE_NONE: u32 = 0 as u32;
pub const IOMMU_COOKIE_DMA_IOVA: u32 = 1 as u32;
pub const IOMMU_COOKIE_DMA_MSI: u32 = 2 as u32;
pub const IOMMU_COOKIE_FAULT_HANDLER: u32 = 3 as u32;
pub const IOMMU_COOKIE_SVA: u32 = 4 as u32;
pub const IOMMU_COOKIE_IOMMUFD: u32 = 5 as u32;

// enum iris_hfi_state
pub const IRIS_STATE_DEINIT: u32 = 1 as u32;
pub const IRIS_STATE_INIT: u32 = 2 as u32;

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

// enum msm_cvp_hfi_type
pub const CVP_HFI_IRIS: u32 = 0 as u32;

// enum msm_cvp_modes
pub const CVP_SECURE: u32 = 1 as u32;
pub const CVP_TURBO: u32 = 2 as u32;
pub const CVP_THUMBNAIL: u32 = 4 as u32;
pub const CVP_LOW_POWER: u32 = 8 as u32;
pub const CVP_REALTIME: u32 = 16 as u32;

// enum msm_cvp_power_mode
pub const CVP_POWER_NORMAL: u32 = 0 as u32;
pub const CVP_POWER_LOW: u32 = 1 as u32;
pub const CVP_POWER_TURBO: u32 = 2 as u32;

// enum msm_cvp_thermal_level
pub const CVP_THERMAL_NORMAL: u32 = 0 as u32;
pub const CVP_THERMAL_LOW: u32 = 1 as u32;
pub const CVP_THERMAL_HIGH: u32 = 2 as u32;
pub const CVP_THERMAL_CRITICAL: u32 = 3 as u32;

// enum op_mode
pub const OP_NORMAL: u32 = 0 as u32;
pub const OP_DRAINING: u32 = 1 as u32;
pub const OP_FLUSH: u32 = 2 as u32;
pub const OP_INVALID: u32 = 3 as u32;

// enum pid_type
pub const PIDTYPE_PID: u32 = 0 as u32;
pub const PIDTYPE_TGID: u32 = 1 as u32;
pub const PIDTYPE_PGID: u32 = 2 as u32;
pub const PIDTYPE_SID: u32 = 3 as u32;
pub const PIDTYPE_MAX: u32 = 4 as u32;

// enum queue_state
pub const QUEUE_INIT: u32 = 0 as u32;
pub const QUEUE_ACTIVE: u32 = 1 as u32;
pub const QUEUE_START: u32 = 2 as u32;
pub const QUEUE_STOP: u32 = 3 as u32;
pub const QUEUE_INVALID: u32 = 4 as u32;

// enum reset_clk_state
pub const RESET_INIT: u32 = 0 as u32;
pub const RESET_ACQUIRED: u32 = 1 as u32;
pub const RESET_RELEASED: u32 = 2 as u32;

// enum session_type
pub const MSM_CVP_USER: u32 = 1 as u32;
pub const MSM_CVP_KERNEL: u32 = 2 as u32;
pub const MSM_CVP_BOOT: u32 = 3 as u32;
pub const MSM_CVP_DSP: u32 = 4 as u32;
pub const MSM_CVP_UNKNOWN: u32 = 5 as u32;
pub const MSM_CVP_MAX_DEVICES: u32 = 5 as u32;

// enum smem_cache_ops
pub const SMEM_CACHE_CLEAN: u32 = 0 as u32;
pub const SMEM_CACHE_INVALIDATE: u32 = 1 as u32;
pub const SMEM_CACHE_CLEAN_INVALIDATE: u32 = 2 as u32;

// enum smem_prop
pub const SMEM_UNCACHED: u32 = 1 as u32;
pub const SMEM_CACHED: u32 = 2 as u32;
pub const SMEM_SECURE: u32 = 4 as u32;
pub const SMEM_CDSP: u32 = 8 as u32;
pub const SMEM_NON_PIXEL: u32 = 16 as u32;
pub const SMEM_PIXEL: u32 = 32 as u32;
pub const SMEM_CAMERA: u32 = 64 as u32;
pub const SMEM_PERSIST: u32 = 256 as u32;

// enum synx_client_id
pub const SYNX_CLIENT_NATIVE: u32 = 0 as u32;
pub const SYNX_CLIENT_GFX_CTX0: u32 = 1 as u32;
pub const SYNX_CLIENT_DPU_CTL0: u32 = 2 as u32;
pub const SYNX_CLIENT_DPU_CTL1: u32 = 3 as u32;
pub const SYNX_CLIENT_DPU_CTL2: u32 = 4 as u32;
pub const SYNX_CLIENT_DPU_CTL3: u32 = 5 as u32;
pub const SYNX_CLIENT_DPU_CTL4: u32 = 6 as u32;
pub const SYNX_CLIENT_DPU_CTL5: u32 = 7 as u32;
pub const SYNX_CLIENT_EVA_CTX0: u32 = 8 as u32;
pub const SYNX_CLIENT_VID_CTX0: u32 = 9 as u32;
pub const SYNX_CLIENT_NSP_CTX0: u32 = 10 as u32;
pub const SYNX_CLIENT_IFE_CTX0: u32 = 11 as u32;
pub const SYNX_CLIENT_ICP_CTX0: u32 = 12 as u32;
pub const SYNX_CLIENT_END: u32 = 13 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX_CTX0: u32 = 1024 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPE_CTX0: u32 = 1088 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID_CTX0: u32 = 1152 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU0_CTL0: u32 = 1216 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU1_CTL0: u32 = 1280 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE0_CTX0: u32 = 1344 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE1_CTX0: u32 = 1408 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE2_CTX0: u32 = 1472 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE3_CTX0: u32 = 1536 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE4_CTX0: u32 = 1600 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE5_CTX0: u32 = 1664 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE6_CTX0: u32 = 1728 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE7_CTX0: u32 = 1792 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE8_CTX0: u32 = 1856 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE9_CTX0: u32 = 1920 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE10_CTX0: u32 = 1984 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE11_CTX0: u32 = 2048 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE12_CTX0: u32 = 2112 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE13_CTX0: u32 = 2176 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE14_CTX0: u32 = 2240 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE15_CTX0: u32 = 2304 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST_CTX0: u32 = 2368 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA_CTX0: u32 = 2432 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR0_CTX0: u32 = 2496 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR1_CTX0: u32 = 2560 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP0_CTX0: u32 = 2624 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP1_CTX0: u32 = 2688 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX1_CTX0: u32 = 2752 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID1_CTX0: u32 = 2816 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA1_CTX0: u32 = 2880 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST1_CTX0: u32 = 2944 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST2_CTX0: u32 = 3008 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST3_CTX0: u32 = 3072 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST4_CTX0: u32 = 3136 as u32;
pub const SYNX_CLIENT_MAX: u32 = 4096 as u32;

// enum synx_import_flags
pub const SYNX_IMPORT_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_IMPORT_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_IMPORT_SYNX_FENCE: u32 = 4 as u32;
pub const SYNX_IMPORT_DMA_FENCE: u32 = 8 as u32;
pub const SYNX_IMPORT_EX_RELEASE: u32 = 16 as u32;
pub const SYNX_IMPORT_REUSABLE: u32 = 32 as u32;

// enum synx_import_type
pub const SYNX_IMPORT_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_IMPORT_ARR_PARAMS: u32 = 2 as u32;
pub const SYNX_IMPORT_INDV_PARAMS_V2: u32 = 3 as u32;
pub const SYNX_IMPORT_ARR_PARAMS_V2: u32 = 4 as u32;

// enum synx_signal_status
pub const SYNX_STATE_SIGNALED_SUCCESS: u32 = 2 as u32;
pub const SYNX_STATE_SIGNALED_CANCEL: u32 = 4 as u32;
pub const SYNX_STATE_SIGNALED_MAX: u32 = 64 as u32;

// enum tzbsp_subsys_state
pub const TZ_SUBSYS_STATE_SUSPEND: u32 = 0 as u32;
pub const TZ_SUBSYS_STATE_RESUME: u32 = 1 as u32;
pub const TZ_SUBSYS_STATE_RESTORE_THRESHOLD: u32 = 2 as u32;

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

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11f92243a7b7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11f92243a7b7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11f92243a7b7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11f92243a7b7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_27147ca1a0ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_27147ca1a0ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_27147ca1a0ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_27147ca1a0ff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5a1463efd694 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5a1463efd694 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5a1463efd694>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5a1463efd694>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_6e0a0e50222e {
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_6e0a0e50222e {}
impl __anon_rec_6e0a0e50222e {
    #[inline(always)]
    pub const unsafe fn __bf_get_bank_spreading_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bank_spreading_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_bank_swzl_level_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bank_swzl_level_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hb_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hb_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mal_length_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mal_length_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_max_channel_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_max_channel_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 27) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 27) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 27) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_6e0a0e50222e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_6e0a0e50222e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_791486fc9bf9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_791486fc9bf9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_791486fc9bf9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_791486fc9bf9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_83146931631b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_83146931631b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_83146931631b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_83146931631b>()];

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

// module-local | clang sizeof=760 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_932c6bc3df50 {
    pub cmd: msm_cvp_cb_cmd_done,
    pub data: msm_cvp_cb_data_done,
    pub _kforge_size_pad: [u8; 760],
}
unsafe impl Sync for __anon_rec_932c6bc3df50 {}
const _: [(); 760] = [(); core::mem::size_of::<__anon_rec_932c6bc3df50>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_932c6bc3df50>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a11103882fd3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a11103882fd3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a11103882fd3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a11103882fd3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac146e7860fe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac146e7860fe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac146e7860fe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac146e7860fe>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_cb0f808c5072 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_cb0f808c5072 {}
impl __anon_rec_cb0f808c5072 {
    #[inline(always)]
    pub const unsafe fn __bf_get_bank_spreading_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bank_spreading_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_bank_swzl_level_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bank_swzl_level_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_hb_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_hb_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mal_length_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mal_length_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_max_channel_override(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_max_channel_override(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_reserved(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 27) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 27) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 27) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_cb0f808c5072>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_cb0f808c5072>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5147388f815 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5147388f815 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5147388f815>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5147388f815>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_def93add7a41 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_def93add7a41 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_def93add7a41>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_def93add7a41>()];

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
pub struct __anon_rec_f3110c84752e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3110c84752e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3110c84752e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3110c84752e>()];

// module-local | clang sizeof=736 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_fa49bdbc90ee {
    pub msg_hdr: cvp_hfi_msg_session_hdr,
    pub resource_hdr: cvp_resource_hdr,
    pub sys_init_done: cvp_hal_sys_init_done,
    pub session_init_done: cvp_hal_session_init_done,
    pub buffer_addr: u32,
    pub _kforge_size_pad: [u8; 736],
}
unsafe impl Sync for __anon_rec_fa49bdbc90ee {}
const _: [(); 736] = [(); core::mem::size_of::<__anon_rec_fa49bdbc90ee>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_fa49bdbc90ee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fe1477637a78 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fe1477637a78 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fe1477637a78>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fe1477637a78>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// module-local | clang sizeof=8 align=4 packed=false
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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct addr_set {
    pub addr_tbl: *mut addr_range, // offset=0
    pub count: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for addr_set {}
const _: [(); 16] = [(); core::mem::size_of::<addr_set>()];
const _: [(); 8] = [(); core::mem::align_of::<addr_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(addr_set, addr_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(addr_set, count)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct allowed_clock_rates_table {
    pub clock_rate: u32, // offset=0
}
unsafe impl Sync for allowed_clock_rates_table {}
const _: [(); 4] = [(); core::mem::size_of::<allowed_clock_rates_table>()];
const _: [(); 4] = [(); core::mem::align_of::<allowed_clock_rates_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(allowed_clock_rates_table, clock_rate)];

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

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_info {
    pub name: *const u8, // offset=0
    pub range: [u32; 2], // offset=8
    pub governor: *const u8, // offset=16
    pub dev: *mut device, // offset=24
    pub devfreq_prof: devfreq_dev_profile, // offset=32
    pub devfreq: *mut devfreq, // offset=104
    pub client: *mut icc_path, // offset=112
    pub is_prfm_gov_used: bool, // offset=120
    _pad_0: [u8; 7],
}
unsafe impl Sync for bus_info {}
const _: [(); 128] = [(); core::mem::size_of::<bus_info>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(bus_info, range)];
const _: [(); 16] = [(); core::mem::offset_of!(bus_info, governor)];
const _: [(); 24] = [(); core::mem::offset_of!(bus_info, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(bus_info, devfreq_prof)];
const _: [(); 104] = [(); core::mem::offset_of!(bus_info, devfreq)];
const _: [(); 112] = [(); core::mem::offset_of!(bus_info, client)];
const _: [(); 120] = [(); core::mem::offset_of!(bus_info, is_prfm_gov_used)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bus_set {
    pub bus_tbl: *mut bus_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for bus_set {}
const _: [(); 16] = [(); core::mem::size_of::<bus_set>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(bus_set, bus_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(bus_set, count)];

// kernel-abi | clang sizeof=168 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct bus_type {
    _pad_0: [u8; 168],
}
unsafe impl Sync for bus_type {}
const _: [(); 168] = [(); core::mem::size_of::<bus_type>()];
const _: [(); 8] = [(); core::mem::align_of::<bus_type>()];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_freq_table {
    pub clk_prof_entries: *mut clock_profile_entry, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for clock_freq_table {}
const _: [(); 16] = [(); core::mem::size_of::<clock_freq_table>()];
const _: [(); 8] = [(); core::mem::align_of::<clock_freq_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_freq_table, clk_prof_entries)];
const _: [(); 8] = [(); core::mem::offset_of!(clock_freq_table, count)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_info {
    pub name: *const u8, // offset=0
    pub clk_id: u32, // offset=8
    _pad_0: [u8; 4],
    pub clk: *mut clk, // offset=16
    pub count: u32, // offset=24
    pub has_scaling: bool, // offset=28
    pub has_mem_retention: bool, // offset=29
    _pad_1: [u8; 2],
}
unsafe impl Sync for clock_info {}
const _: [(); 32] = [(); core::mem::size_of::<clock_info>()];
const _: [(); 8] = [(); core::mem::align_of::<clock_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(clock_info, clk_id)];
const _: [(); 16] = [(); core::mem::offset_of!(clock_info, clk)];
const _: [(); 24] = [(); core::mem::offset_of!(clock_info, count)];
const _: [(); 28] = [(); core::mem::offset_of!(clock_info, has_scaling)];
const _: [(); 29] = [(); core::mem::offset_of!(clock_info, has_mem_retention)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_profile_entry {
    pub codec_mask: u32, // offset=0
    pub vpp_cycles: u32, // offset=4
    pub vsp_cycles: u32, // offset=8
    pub low_power_cycles: u32, // offset=12
}
unsafe impl Sync for clock_profile_entry {}
const _: [(); 16] = [(); core::mem::size_of::<clock_profile_entry>()];
const _: [(); 4] = [(); core::mem::align_of::<clock_profile_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_profile_entry, codec_mask)];
const _: [(); 4] = [(); core::mem::offset_of!(clock_profile_entry, vpp_cycles)];
const _: [(); 8] = [(); core::mem::offset_of!(clock_profile_entry, vsp_cycles)];
const _: [(); 12] = [(); core::mem::offset_of!(clock_profile_entry, low_power_cycles)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clock_set {
    pub clock_tbl: *mut clock_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for clock_set {}
const _: [(); 16] = [(); core::mem::size_of::<clock_set>()];
const _: [(); 8] = [(); core::mem::align_of::<clock_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(clock_set, clock_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(clock_set, count)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct context_bank_info {
    pub list: list_head, // offset=0
    pub name: *const u8, // offset=16
    pub buffer_type: u32, // offset=24
    pub is_secure: bool, // offset=28
    _pad_0: [u8; 3],
    pub addr_range: addr_range, // offset=32
    pub dev: *mut device, // offset=40
    pub domain: *mut iommu_domain, // offset=48
}
unsafe impl Sync for context_bank_info {}
const _: [(); 56] = [(); core::mem::size_of::<context_bank_info>()];
const _: [(); 8] = [(); core::mem::align_of::<context_bank_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(context_bank_info, list)];
const _: [(); 16] = [(); core::mem::offset_of!(context_bank_info, name)];
const _: [(); 24] = [(); core::mem::offset_of!(context_bank_info, buffer_type)];
const _: [(); 28] = [(); core::mem::offset_of!(context_bank_info, is_secure)];
const _: [(); 32] = [(); core::mem::offset_of!(context_bank_info, addr_range)];
const _: [(); 40] = [(); core::mem::offset_of!(context_bank_info, dev)];
const _: [(); 48] = [(); core::mem::offset_of!(context_bank_info, domain)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cpu_topology {
    _pad_0: [u8; 8],
    pub cluster_id: i32, // offset=8
    _pad_1: [u8; 36],
}
unsafe impl Sync for cpu_topology {}
const _: [(); 48] = [(); core::mem::size_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::align_of::<cpu_topology>()];
const _: [(); 8] = [(); core::mem::offset_of!(cpu_topology, cluster_id)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_buf_data {
    pub device_addr: u32, // offset=0
    pub size: u32, // offset=4
}
unsafe impl Sync for cvp_buf_data {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_buf_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_buf_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_buf_data, device_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_buf_data, size)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_buf_type {
    pub fd: i32, // offset=0
    pub size: u32, // offset=4
    pub offset: u32, // offset=8
    pub flags: u32, // offset=12
    pub reserved1: u32, // offset=16
    pub reserved2: u32, // offset=20
    pub fence_type: u32, // offset=24
    pub input_handle: u32, // offset=28
    pub output_handle: u32, // offset=32
    pub debug_flags: u32, // offset=36
    pub crc: u32, // offset=40
}
unsafe impl Sync for cvp_buf_type {}
const _: [(); 44] = [(); core::mem::size_of::<cvp_buf_type>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_buf_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_buf_type, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_buf_type, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_buf_type, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_buf_type, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_buf_type, reserved1)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_buf_type, reserved2)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_buf_type, fence_type)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_buf_type, input_handle)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_buf_type, output_handle)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_buf_type, debug_flags)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_buf_type, crc)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_bus_vote_data {
    pub domain: u32, // offset=0
    pub ddr_bw: u32, // offset=4
    pub sys_cache_bw: u32, // offset=8
    pub power_mode: u32, // offset=12
    pub use_sys_cache: bool, // offset=16
    _pad_0: [u8; 3],
}
unsafe impl Sync for cvp_bus_vote_data {}
const _: [(); 20] = [(); core::mem::size_of::<cvp_bus_vote_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_bus_vote_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_bus_vote_data, domain)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_bus_vote_data, ddr_bw)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_bus_vote_data, sys_cache_bw)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_bus_vote_data, power_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_bus_vote_data, use_sys_cache)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_clock_data {
    pub buffer_counter: i32, // offset=0
    pub load: i32, // offset=4
    pub load_low: i32, // offset=8
    pub load_norm: i32, // offset=12
    pub load_high: i32, // offset=16
    pub min_threshold: i32, // offset=20
    pub max_threshold: i32, // offset=24
    _pad_0: [u8; 4],
    pub bitrate: u64, // offset=32
    pub min_freq: u64, // offset=40
    pub curr_freq: u64, // offset=48
    pub ddr_bw: u32, // offset=56
    pub sys_cache_bw: u32, // offset=60
    pub operating_rate: u32, // offset=64
    pub low_latency_mode: bool, // offset=68
    pub turbo_mode: bool, // offset=69
    _pad_1: [u8; 2],
}
unsafe impl Sync for cvp_clock_data {}
const _: [(); 72] = [(); core::mem::size_of::<cvp_clock_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_clock_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_clock_data, buffer_counter)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_clock_data, load)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_clock_data, load_low)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_clock_data, load_norm)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_clock_data, load_high)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_clock_data, min_threshold)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_clock_data, max_threshold)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_clock_data, bitrate)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_clock_data, min_freq)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_clock_data, curr_freq)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_clock_data, ddr_bw)];
const _: [(); 60] = [(); core::mem::offset_of!(cvp_clock_data, sys_cache_bw)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_clock_data, operating_rate)];
const _: [(); 68] = [(); core::mem::offset_of!(cvp_clock_data, low_latency_mode)];
const _: [(); 69] = [(); core::mem::offset_of!(cvp_clock_data, turbo_mode)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_core_inst_pair {
    pub core: *mut msm_cvp_core, // offset=0
    pub inst: *mut msm_cvp_inst, // offset=8
}
unsafe impl Sync for cvp_core_inst_pair {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_core_inst_pair>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_core_inst_pair>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_core_inst_pair, core)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_core_inst_pair, inst)];

// module-local | clang sizeof=47664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_debug_log {
    pub noc_log: cvp_noc_log, // offset=0
    pub snapshot_index: u32, // offset=2220
    pub snapshot: [inst_snapshot; 16], // offset=2224
}
unsafe impl Sync for cvp_debug_log {}
const _: [(); 47664] = [(); core::mem::size_of::<cvp_debug_log>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_debug_log>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_debug_log, noc_log)];
const _: [(); 2220] = [(); core::mem::offset_of!(cvp_debug_log, snapshot_index)];
const _: [(); 2224] = [(); core::mem::offset_of!(cvp_debug_log, snapshot)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dma_buf_vmap {
    pub map: iosys_map, // offset=0
    pub vaddr: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for cvp_dma_buf_vmap {}
const _: [(); 24] = [(); core::mem::size_of::<cvp_dma_buf_vmap>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dma_buf_vmap>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dma_buf_vmap, map)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dma_buf_vmap, vaddr)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dma_mapping_info {
    pub dev: *mut device, // offset=0
    pub domain: *mut iommu_domain, // offset=8
    pub table: *mut sg_table, // offset=16
    pub attach: *mut dma_buf_attachment, // offset=24
    pub buf: *mut dma_buf, // offset=32
    pub cb_info: *mut core::ffi::c_void, // offset=40
}
unsafe impl Sync for cvp_dma_mapping_info {}
const _: [(); 48] = [(); core::mem::size_of::<cvp_dma_mapping_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dma_mapping_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dma_mapping_info, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dma_mapping_info, domain)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dma_mapping_info, table)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_dma_mapping_info, attach)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_dma_mapping_info, buf)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_dma_mapping_info, cb_info)];

// module-local | clang sizeof=552 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dmamap_cache {
    pub usage_bitmap: u64, // offset=0
    pub lock: mutex, // offset=8
    pub entries: [*mut msm_cvp_smem; 64], // offset=32
    pub nr: u32, // offset=544
    _pad_0: [u8; 4],
}
unsafe impl Sync for cvp_dmamap_cache {}
const _: [(); 552] = [(); core::mem::size_of::<cvp_dmamap_cache>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dmamap_cache>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dmamap_cache, usage_bitmap)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dmamap_cache, lock)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_dmamap_cache, entries)];
const _: [(); 544] = [(); core::mem::offset_of!(cvp_dmamap_cache, nr)];

// module-local | clang sizeof=432 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp2cpu_cmd {
    pub r#type: u32, // offset=0
    pub ver: u32, // offset=4
    pub len: u32, // offset=8
    pub session_type: u32, // offset=12
    pub kernel_mask: u32, // offset=16
    pub session_prio: u32, // offset=20
    pub is_secure: u32, // offset=24
    pub dsp_access_mask: u32, // offset=28
    pub session_id: u32, // offset=32
    pub session_cpu_low: u32, // offset=36
    pub session_cpu_high: u32, // offset=40
    pub pid: i32, // offset=44
    pub power_req: eva_power_req, // offset=48
    pub sbuf: eva_mem_remote, // offset=104
    pub transaction_id: u32, // offset=144
    pub session_name: [u8; 256], // offset=148
    pub data: [u32; 7], // offset=404
}
unsafe impl Sync for cvp_dsp2cpu_cmd {}
const _: [(); 432] = [(); core::mem::size_of::<cvp_dsp2cpu_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dsp2cpu_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, ver)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, len)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, kernel_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_prio)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, is_secure)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, dsp_access_mask)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_id)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_cpu_low)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_cpu_high)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, pid)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, power_req)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, sbuf)];
const _: [(); 144] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, transaction_id)];
const _: [(); 148] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, session_name)];
const _: [(); 404] = [(); core::mem::offset_of!(cvp_dsp2cpu_cmd, data)];

// module-local | clang sizeof=1088 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_apps {
    pub tx_lock: mutex, // offset=0
    pub rx_lock: mutex, // offset=24
    pub driver_name_lock: mutex, // offset=48
    pub chan: *mut rpmsg_device, // offset=72
    pub state: u32, // offset=80
    pub debug_mask: u32, // offset=84
    pub hyp_assigned: bool, // offset=88
    _pad_0: [u8; 7],
    pub addr: u64, // offset=96
    pub size: u32, // offset=104
    _pad_1: [u8; 4],
    pub completions: [completion; 9], // offset=112
    pub pending_dsp2cpu_cmd: cvp_dsp2cpu_cmd, // offset=400
    pub pending_dsp2cpu_rsp: cvp_dsp_rsp_msg, // offset=832
    _pad_2: [u8; 4],
    pub dsp_thread: *mut task_struct, // offset=864
    pub dmabuf_f_op: *const file_operations, // offset=872
    pub buf_num: u32, // offset=880
    _pad_3: [u8; 4],
    pub fastrpc_driver_list: msm_cvp_list, // offset=888
    pub cvp_fastrpc_name: [driver_name; 8], // offset=928
}
unsafe impl Sync for cvp_dsp_apps {}
const _: [(); 1088] = [(); core::mem::size_of::<cvp_dsp_apps>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dsp_apps>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_apps, tx_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_dsp_apps, rx_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_dsp_apps, driver_name_lock)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_dsp_apps, chan)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_dsp_apps, state)];
const _: [(); 84] = [(); core::mem::offset_of!(cvp_dsp_apps, debug_mask)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_dsp_apps, hyp_assigned)];
const _: [(); 96] = [(); core::mem::offset_of!(cvp_dsp_apps, addr)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_dsp_apps, size)];
const _: [(); 112] = [(); core::mem::offset_of!(cvp_dsp_apps, completions)];
const _: [(); 400] = [(); core::mem::offset_of!(cvp_dsp_apps, pending_dsp2cpu_cmd)];
const _: [(); 832] = [(); core::mem::offset_of!(cvp_dsp_apps, pending_dsp2cpu_rsp)];
const _: [(); 864] = [(); core::mem::offset_of!(cvp_dsp_apps, dsp_thread)];
const _: [(); 872] = [(); core::mem::offset_of!(cvp_dsp_apps, dmabuf_f_op)];
const _: [(); 880] = [(); core::mem::offset_of!(cvp_dsp_apps, buf_num)];
const _: [(); 888] = [(); core::mem::offset_of!(cvp_dsp_apps, fastrpc_driver_list)];
const _: [(); 928] = [(); core::mem::offset_of!(cvp_dsp_apps, cvp_fastrpc_name)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_cmd_msg {
    pub r#type: u32, // offset=0
    pub ret: i32, // offset=4
    pub msg_ptr: u64, // offset=8
    pub msg_ptr_len: u32, // offset=16
    pub buff_fd_iova: u32, // offset=20
    pub buff_index: u32, // offset=24
    pub buff_size: u32, // offset=28
    pub session_id: u32, // offset=32
    pub ddr_type: i32, // offset=36
    pub buff_fd: u32, // offset=40
    pub buff_offset: u32, // offset=44
    pub buff_fd_size: u32, // offset=48
    pub eva_dsp_debug_mask: u32, // offset=52
    pub session_cpu_low: u32, // offset=56
    pub session_cpu_high: u32, // offset=60
    pub sbuf: eva_mem_remote, // offset=64
    pub reserved1: u32, // offset=104
    pub reserved2: u32, // offset=108
}
unsafe impl Sync for cvp_dsp_cmd_msg {}
const _: [(); 112] = [(); core::mem::size_of::<cvp_dsp_cmd_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dsp_cmd_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, ret)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, msg_ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, msg_ptr_len)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_fd_iova)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_index)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_size)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, session_id)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, ddr_type)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_fd)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_offset)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, buff_fd_size)];
const _: [(); 52] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, eva_dsp_debug_mask)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, session_cpu_low)];
const _: [(); 60] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, session_cpu_high)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, sbuf)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, reserved1)];
const _: [(); 108] = [(); core::mem::offset_of!(cvp_dsp_cmd_msg, reserved2)];

// module-local | clang sizeof=312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_fastrpc_driver_entry {
    pub list: list_head, // offset=0
    pub handle: u32, // offset=16
    pub session_cnt: u32, // offset=20
    pub driver_name_idx: u32, // offset=24
    pub refcount: atomic_t, // offset=28
    pub cvp_fastrpc_driver: fastrpc_driver, // offset=32
    pub cvp_fastrpc_device: *mut fastrpc_device, // offset=232
    pub fastrpc_probe_completion: completion, // offset=240
    pub dsp_sessions: msm_cvp_list, // offset=272
}
unsafe impl Sync for cvp_dsp_fastrpc_driver_entry {}
const _: [(); 312] = [(); core::mem::size_of::<cvp_dsp_fastrpc_driver_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_dsp_fastrpc_driver_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, handle)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, session_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, driver_name_idx)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, refcount)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, cvp_fastrpc_driver)];
const _: [(); 232] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, cvp_fastrpc_device)];
const _: [(); 240] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, fastrpc_probe_completion)];
const _: [(); 272] = [(); core::mem::offset_of!(cvp_dsp_fastrpc_driver_entry, dsp_sessions)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_rsp_msg {
    pub r#type: u32, // offset=0
    pub ret: i32, // offset=4
    pub dsp_state: u32, // offset=8
    pub reserved: [u32; 4], // offset=12
}
unsafe impl Sync for cvp_dsp_rsp_msg {}
const _: [(); 28] = [(); core::mem::size_of::<cvp_dsp_rsp_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_dsp_rsp_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_rsp_msg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp_rsp_msg, ret)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dsp_rsp_msg, dsp_state)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_dsp_rsp_msg, reserved)];

// module-local | clang sizeof=279104 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_trace {
    pub sessions: [cvp_dsp_trace_session; 16], // offset=0
}
unsafe impl Sync for cvp_dsp_trace {}
const _: [(); 279104] = [(); core::mem::size_of::<cvp_dsp_trace>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_dsp_trace>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_trace, sessions)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_trace_buf {
    pub iova: u32, // offset=0
    pub pkt_type: u32, // offset=4
    pub buf_idx: u32, // offset=8
    pub transaction_id: u32, // offset=12
    pub fd: u32, // offset=16
}
unsafe impl Sync for cvp_dsp_trace_buf {}
const _: [(); 20] = [(); core::mem::size_of::<cvp_dsp_trace_buf>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_dsp_trace_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_trace_buf, iova)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp_trace_buf, pkt_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dsp_trace_buf, buf_idx)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_dsp_trace_buf, transaction_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_dsp_trace_buf, fd)];

// module-local | clang sizeof=2052 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_trace_instance {
    pub feature_type: u32, // offset=0
    pub config_pkt: [u32; 512], // offset=4
}
unsafe impl Sync for cvp_dsp_trace_instance {}
const _: [(); 2052] = [(); core::mem::size_of::<cvp_dsp_trace_instance>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_dsp_trace_instance>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_trace_instance, feature_type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp_trace_instance, config_pkt)];

// module-local | clang sizeof=17444 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_dsp_trace_session {
    pub session_id: u32, // offset=0
    pub buf_cnt: u32, // offset=4
    pub inst_cnt: u32, // offset=8
    pub instance: [cvp_dsp_trace_instance; 6], // offset=12
    pub buf: [cvp_dsp_trace_buf; 256], // offset=12324
}
unsafe impl Sync for cvp_dsp_trace_session {}
const _: [(); 17444] = [(); core::mem::size_of::<cvp_dsp_trace_session>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_dsp_trace_session>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_dsp_trace_session, session_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_dsp_trace_session, buf_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_dsp_trace_session, inst_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_dsp_trace_session, instance)];
const _: [(); 12324] = [(); core::mem::offset_of!(cvp_dsp_trace_session, buf)];

// module-local | clang sizeof=320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_fence_command {
    pub list: list_head, // offset=0
    pub frame_id: u64, // offset=16
    pub mode: u32, // offset=24
    pub signature: u32, // offset=28
    pub num_fences: u32, // offset=32
    pub output_index: u32, // offset=36
    pub r#type: u32, // offset=40
    pub synx: [u32; 64], // offset=44
    _pad_0: [u8; 4],
    pub pkt: *mut cvp_hfi_cmd_session_hdr, // offset=304
    pub msg_pkt: *mut cvp_hfi_msg_session_hdr, // offset=312
}
unsafe impl Sync for cvp_fence_command {}
const _: [(); 320] = [(); core::mem::size_of::<cvp_fence_command>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_fence_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_fence_command, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_fence_command, frame_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_fence_command, mode)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_fence_command, signature)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_fence_command, num_fences)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_fence_command, output_index)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_fence_command, r#type)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_fence_command, synx)];
const _: [(); 304] = [(); core::mem::offset_of!(cvp_fence_command, pkt)];
const _: [(); 312] = [(); core::mem::offset_of!(cvp_fence_command, msg_pkt)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_fence_queue {
    pub lock: mutex, // offset=0
    pub state: u32, // offset=24
    pub mode: u32, // offset=28
    pub wait_list: list_head, // offset=32
    pub wq: wait_queue_head, // offset=48
    pub sched_list: list_head, // offset=72
}
unsafe impl Sync for cvp_fence_queue {}
const _: [(); 88] = [(); core::mem::size_of::<cvp_fence_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_fence_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_fence_queue, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_fence_queue, state)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_fence_queue, mode)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_fence_queue, wait_list)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_fence_queue, wq)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_fence_queue, sched_list)];

// module-local | clang sizeof=5136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_frame_bufs {
    pub ktid: u64, // offset=0
    pub nr: u32, // offset=8
    _pad_0: [u8; 4],
    pub smem: [msm_cvp_smem; 40], // offset=16
}
unsafe impl Sync for cvp_frame_bufs {}
const _: [(); 5136] = [(); core::mem::size_of::<cvp_frame_bufs>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_frame_bufs>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_frame_bufs, ktid)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_frame_bufs, nr)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_frame_bufs, smem)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_fw_reg_mappings {
    pub ipclite_iova: u64, // offset=0
    pub ipclite_phyaddr: u64, // offset=8
    pub ipclite_size: u32, // offset=16
    _pad_0: [u8; 4],
    pub hwmutex_iova: u64, // offset=24
    pub hwmutex_phyaddr: u64, // offset=32
    pub hwmutex_size: u32, // offset=40
    _pad_1: [u8; 4],
    pub aon_iova: u64, // offset=48
    pub aon_phyaddr: u64, // offset=56
    pub aon_size: u32, // offset=64
    _pad_2: [u8; 4],
    pub timer_iova: u64, // offset=72
    pub timer_phyaddr: u64, // offset=80
    pub timer_size: u32, // offset=88
    _pad_3: [u8; 4],
}
unsafe impl Sync for cvp_fw_reg_mappings {}
const _: [(); 96] = [(); core::mem::size_of::<cvp_fw_reg_mappings>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_fw_reg_mappings>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, ipclite_iova)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, ipclite_phyaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, ipclite_size)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, hwmutex_iova)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, hwmutex_phyaddr)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, hwmutex_size)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, aon_iova)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, aon_phyaddr)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, aon_size)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, timer_iova)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, timer_phyaddr)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_fw_reg_mappings, timer_size)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_gh_msgq_config {
    pub peer_id: i32, // offset=0
    pub label: i32, // offset=4
    pub handle: *mut core::ffi::c_void, // offset=8
    pub rm_nb: notifier_block, // offset=16
}
unsafe impl Sync for cvp_gh_msgq_config {}
const _: [(); 40] = [(); core::mem::size_of::<cvp_gh_msgq_config>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_gh_msgq_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_gh_msgq_config, peer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_gh_msgq_config, label)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_gh_msgq_config, handle)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_gh_msgq_config, rm_nb)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_cmd_pkt_hdr {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
}
unsafe impl Sync for cvp_hal_cmd_pkt_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hal_cmd_pkt_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hal_cmd_pkt_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_cmd_pkt_hdr, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hal_cmd_pkt_hdr, packet_type)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_data {
    pub irq: u32, // offset=0
    pub irq_wd: u32, // offset=4
    pub firmware_base: u64, // offset=8
    pub register_base: *mut u8, // offset=16
    pub gcc_reg_base: *mut u8, // offset=24
    pub register_size: u32, // offset=32
    pub gcc_reg_size: u32, // offset=36
}
unsafe impl Sync for cvp_hal_data {}
const _: [(); 40] = [(); core::mem::size_of::<cvp_hal_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hal_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_data, irq)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hal_data, irq_wd)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hal_data, firmware_base)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hal_data, register_base)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hal_data, gcc_reg_base)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hal_data, register_size)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_hal_data, gcc_reg_size)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_fw_info {
    pub version: [u8; 128], // offset=0
    pub base_addr: u64, // offset=128
    pub register_base: i32, // offset=136
    pub register_size: i32, // offset=140
    pub irq: i32, // offset=144
    _pad_0: [u8; 4],
}
unsafe impl Sync for cvp_hal_fw_info {}
const _: [(); 152] = [(); core::mem::size_of::<cvp_hal_fw_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hal_fw_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_fw_info, version)];
const _: [(); 128] = [(); core::mem::offset_of!(cvp_hal_fw_info, base_addr)];
const _: [(); 136] = [(); core::mem::offset_of!(cvp_hal_fw_info, register_base)];
const _: [(); 140] = [(); core::mem::offset_of!(cvp_hal_fw_info, register_size)];
const _: [(); 144] = [(); core::mem::offset_of!(cvp_hal_fw_info, irq)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_msg_pkt_hdr {
    pub size: u32, // offset=0
    pub packet: u32, // offset=4
}
unsafe impl Sync for cvp_hal_msg_pkt_hdr {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hal_msg_pkt_hdr>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hal_msg_pkt_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_msg_pkt_hdr, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hal_msg_pkt_hdr, packet)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_ops {
    pub interrupt_init: Option<unsafe extern "C" fn(*mut iris_hfi_device)>, // offset=0
    pub setup_dsp_uc_memmap: Option<unsafe extern "C" fn(*mut iris_hfi_device)>, // offset=8
    pub power_off_controller: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=16
    pub power_off_core: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=24
    pub power_on_controller: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=32
    pub power_on_core: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=40
    pub noc_error_info: Option<unsafe extern "C" fn(*mut iris_hfi_device)>, // offset=48
    pub check_ctl_power_on: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=56
    pub check_core_power_on: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=64
    pub print_sbm_regs: Option<unsafe extern "C" fn(*mut iris_hfi_device)>, // offset=72
    pub set_registers: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=80
    pub dump_noc_regs: Option<unsafe extern "C" fn(*mut iris_hfi_device)>, // offset=88
    pub enable_hw_power_collapse: Option<unsafe extern "C" fn(*mut iris_hfi_device) -> i32>, // offset=96
    pub reset_control_assert_name: Option<unsafe extern "C" fn(*mut iris_hfi_device, *const u8) -> i32>, // offset=104
    pub reset_control_deassert_name: Option<unsafe extern "C" fn(*mut iris_hfi_device, *const u8) -> i32>, // offset=112
    pub reset_control_acquire_name: Option<unsafe extern "C" fn(*mut iris_hfi_device, *const u8) -> i32>, // offset=120
    pub reset_control_release_name: Option<unsafe extern "C" fn(*mut iris_hfi_device, *const u8) -> i32>, // offset=128
}
unsafe impl Sync for cvp_hal_ops {}
const _: [(); 136] = [(); core::mem::size_of::<cvp_hal_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hal_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_ops, interrupt_init)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hal_ops, setup_dsp_uc_memmap)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hal_ops, power_off_controller)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hal_ops, power_off_core)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hal_ops, power_on_controller)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hal_ops, power_on_core)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hal_ops, noc_error_info)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_hal_ops, check_ctl_power_on)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_hal_ops, check_core_power_on)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_hal_ops, print_sbm_regs)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_hal_ops, set_registers)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_hal_ops, dump_noc_regs)];
const _: [(); 96] = [(); core::mem::offset_of!(cvp_hal_ops, enable_hw_power_collapse)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_hal_ops, reset_control_assert_name)];
const _: [(); 112] = [(); core::mem::offset_of!(cvp_hal_ops, reset_control_deassert_name)];
const _: [(); 120] = [(); core::mem::offset_of!(cvp_hal_ops, reset_control_acquire_name)];
const _: [(); 128] = [(); core::mem::offset_of!(cvp_hal_ops, reset_control_release_name)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_session {
    pub list: list_head, // offset=0
    pub session_id: *mut core::ffi::c_void, // offset=16
    pub flags: u32, // offset=24
    _pad_0: [u8; 4],
    pub device: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for cvp_hal_session {}
const _: [(); 40] = [(); core::mem::size_of::<cvp_hal_session>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hal_session>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_session, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hal_session, session_id)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hal_session, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hal_session, device)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_session_cmd_pkt {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
}
unsafe impl Sync for cvp_hal_session_cmd_pkt {}
const _: [(); 12] = [(); core::mem::size_of::<cvp_hal_session_cmd_pkt>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hal_session_cmd_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_session_cmd_pkt, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hal_session_cmd_pkt, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hal_session_cmd_pkt, session_id)];

// module-local | clang sizeof=732 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_session_init_done {
    pub capability: msm_cvp_capability, // offset=0
}
unsafe impl Sync for cvp_hal_session_init_done {}
const _: [(); 732] = [(); core::mem::size_of::<cvp_hal_session_init_done>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hal_session_init_done>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_session_init_done, capability)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hal_sys_init_done {
    pub dec_codec_supported: u32, // offset=0
    pub enc_codec_supported: u32, // offset=4
    pub codec_count: u32, // offset=8
    _pad_0: [u8; 4],
    pub capabilities: *mut msm_cvp_capability, // offset=16
    pub max_sessions_supported: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for cvp_hal_sys_init_done {}
const _: [(); 32] = [(); core::mem::size_of::<cvp_hal_sys_init_done>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hal_sys_init_done>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hal_sys_init_done, dec_codec_supported)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hal_sys_init_done, enc_codec_supported)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hal_sys_init_done, codec_count)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hal_sys_init_done, capabilities)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hal_sys_init_done, max_sessions_supported)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_buf_type {
    pub iova: u32, // offset=0
    pub size: u32, // offset=4
    pub offset: u32, // offset=8
    pub flags: u32, // offset=12
    pub reserved1: u32, // offset=16
    pub reserved2: u32, // offset=20
    pub fence_type: u32, // offset=24
    pub input_handle: u32, // offset=28
    pub output_handle: u32, // offset=32
    pub ndebug_flags: u32, // offset=36
    pub ncrc: u32, // offset=40
}
unsafe impl Sync for cvp_hfi_buf_type {}
const _: [(); 44] = [(); core::mem::size_of::<cvp_hfi_buf_type>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_buf_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_buf_type, iova)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_buf_type, size)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_buf_type, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_buf_type, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_buf_type, reserved1)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_buf_type, reserved2)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_buf_type, fence_type)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_hfi_buf_type, input_handle)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_buf_type, output_handle)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_hfi_buf_type, ndebug_flags)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_buf_type, ncrc)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_client {
    pub transaction_id: u32, // offset=0
    pub data1: u32, // offset=4
    pub data2: u32, // offset=8
    pub kdata: u64, // offset=12
    pub reserved1: u32, // offset=20
    pub reserved2: u32, // offset=24
}
unsafe impl Sync for cvp_hfi_client {}
const _: [(); 28] = [(); core::mem::size_of::<cvp_hfi_client>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_client, transaction_id)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_client, data1)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_client, data2)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_client, kdata)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_client, reserved1)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_client, reserved2)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_session_get_property_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub num_properties: u32, // offset=12
    pub rg_property_data: [u32; 1], // offset=16
}
unsafe impl Sync for cvp_hfi_cmd_session_get_property_packet {}
const _: [(); 20] = [(); core::mem::size_of::<cvp_hfi_cmd_session_get_property_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_session_get_property_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_get_property_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_get_property_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_get_property_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_get_property_packet, num_properties)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_get_property_packet, rg_property_data)];

// module-local | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_session_hdr {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub client_data: cvp_hfi_client, // offset=12
    pub stream_idx: u32, // offset=40
}
unsafe impl Sync for cvp_hfi_cmd_session_hdr {}
const _: [(); 44] = [(); core::mem::size_of::<cvp_hfi_cmd_session_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_cmd_session_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_hdr, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_hdr, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_hdr, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_hdr, client_data)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_hdr, stream_idx)];

// module-local | clang sizeof=84 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_session_set_buffers_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub client_data: cvp_hfi_client, // offset=12
    pub buf_type: cvp_hfi_buf_type, // offset=40
}
unsafe impl Sync for cvp_hfi_cmd_session_set_buffers_packet {}
const _: [(); 84] = [(); core::mem::size_of::<cvp_hfi_cmd_session_set_buffers_packet>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_cmd_session_set_buffers_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_set_buffers_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_set_buffers_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_set_buffers_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_set_buffers_packet, client_data)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_set_buffers_packet, buf_type)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_session_sync_process_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub sync_id: u32, // offset=12
    pub rg_data: [u32; 0], // offset=16
}
unsafe impl Sync for cvp_hfi_cmd_session_sync_process_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_cmd_session_sync_process_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_session_sync_process_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_sync_process_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_sync_process_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_sync_process_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_sync_process_packet, sync_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_cmd_session_sync_process_packet, rg_data)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_get_property_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub num_properties: u32, // offset=8
    pub rg_property_data: [u32; 0], // offset=12
}
unsafe impl Sync for cvp_hfi_cmd_sys_get_property_packet {}
const _: [(); 12] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_get_property_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_get_property_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_get_property_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_get_property_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_get_property_packet, num_properties)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_get_property_packet, rg_property_data)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_init_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub arch_type: u32, // offset=8
}
unsafe impl Sync for cvp_hfi_cmd_sys_init_packet {}
const _: [(); 12] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_init_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_init_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_init_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_init_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_init_packet, arch_type)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_pc_prep_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
}
unsafe impl Sync for cvp_hfi_cmd_sys_pc_prep_packet {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_pc_prep_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_pc_prep_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_pc_prep_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_pc_prep_packet, packet_type)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_release_resource_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub resource_type: u32, // offset=8
    pub resource_handle: u32, // offset=12
}
unsafe impl Sync for cvp_hfi_cmd_sys_release_resource_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_release_resource_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_release_resource_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_release_resource_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_release_resource_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_release_resource_packet, resource_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_release_resource_packet, resource_handle)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_session_init_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub session_type: u32, // offset=12
    pub session_kmask: u32, // offset=16
    pub session_prio: u32, // offset=20
    pub is_secure: u32, // offset=24
    pub dsp_ac_mask: u32, // offset=28
}
unsafe impl Sync for cvp_hfi_cmd_sys_session_init_packet {}
const _: [(); 32] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_session_init_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_session_init_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, session_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, session_kmask)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, session_prio)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, is_secure)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_session_init_packet, dsp_ac_mask)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_set_property_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub num_properties: u32, // offset=8
    pub rg_property_data: [u32; 0], // offset=12
}
unsafe impl Sync for cvp_hfi_cmd_sys_set_property_packet {}
const _: [(); 12] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_set_property_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_set_property_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_property_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_property_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_property_packet, num_properties)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_property_packet, rg_property_data)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_set_resource_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub resource_handle: u32, // offset=8
    pub resource_type: u32, // offset=12
    pub rg_resource_data: [u32; 0], // offset=16
}
unsafe impl Sync for cvp_hfi_cmd_sys_set_resource_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_set_resource_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_set_resource_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_resource_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_resource_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_resource_packet, resource_handle)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_resource_packet, resource_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_resource_packet, rg_resource_data)];

// module-local | clang sizeof=40 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_set_ubwc_config_packet_type {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub override_bit_info: __anon_rec_cb0f808c5072, // offset=8
    pub max_channels: u32, // offset=12
    pub mal_length: u32, // offset=16
    pub highest_bank_bit: u32, // offset=20
    pub bank_swzl_level: u32, // offset=24
    pub bank_spreading: u32, // offset=28
    pub reserved: [u32; 2], // offset=32
}
unsafe impl Sync for cvp_hfi_cmd_sys_set_ubwc_config_packet_type {}
const _: [(); 40] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_set_ubwc_config_packet_type>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_set_ubwc_config_packet_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, override_bit_info)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, max_channels)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, mal_length)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, highest_bank_bit)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, bank_swzl_level)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, bank_spreading)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_set_ubwc_config_packet_type, reserved)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_cmd_sys_test_ssr_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub trigger_type: u32, // offset=8
}
unsafe impl Sync for cvp_hfi_cmd_sys_test_ssr_packet {}
const _: [(); 12] = [(); core::mem::size_of::<cvp_hfi_cmd_sys_test_ssr_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_cmd_sys_test_ssr_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_test_ssr_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_test_ssr_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_cmd_sys_test_ssr_packet, trigger_type)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_debug_config {
    pub debug_config: u32, // offset=0
    pub debug_mode: u32, // offset=4
}
unsafe impl Sync for cvp_hfi_debug_config {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hfi_debug_config>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_debug_config>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_debug_config, debug_config)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_debug_config, debug_mode)];

// module-local | clang sizeof=52 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_dumpmsg_session_hdr {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub client_data: cvp_hfi_client, // offset=16
    pub dump_offset: u32, // offset=44
    pub dump_size: u32, // offset=48
}
unsafe impl Sync for cvp_hfi_dumpmsg_session_hdr {}
const _: [(); 52] = [(); core::mem::size_of::<cvp_hfi_dumpmsg_session_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_dumpmsg_session_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, client_data)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, dump_offset)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_dumpmsg_session_hdr, dump_size)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_enable {
    pub enable: u32, // offset=0
}
unsafe impl Sync for cvp_hfi_enable {}
const _: [(); 4] = [(); core::mem::size_of::<cvp_hfi_enable>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_enable>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_enable, enable)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_mem_map {
    pub virtual_addr: u32, // offset=0
    pub physical_addr: u32, // offset=4
    pub size: u32, // offset=8
    pub attr: u32, // offset=12
}
unsafe impl Sync for cvp_hfi_mem_map {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_mem_map>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_mem_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_mem_map, virtual_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_mem_map, physical_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_mem_map, size)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_mem_map, attr)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_mem_map_table {
    pub mem_map_num_entries: u32, // offset=0
    pub mem_map_table_base_addr: u32, // offset=4
}
unsafe impl Sync for cvp_hfi_mem_map_table {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hfi_mem_map_table>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_mem_map_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_mem_map_table, mem_map_num_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_mem_map_table, mem_map_table_base_addr)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_event_notify_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub event_id: u32, // offset=12
    pub event_data1: u32, // offset=16
    pub event_data2: u32, // offset=20
    pub rg_ext_event_data: [u32; 0], // offset=24
}
unsafe impl Sync for cvp_hfi_msg_event_notify_packet {}
const _: [(); 24] = [(); core::mem::size_of::<cvp_hfi_msg_event_notify_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_event_notify_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, event_id)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, event_data1)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, event_data2)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_msg_event_notify_packet, rg_ext_event_data)];

// module-local | clang sizeof=48 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_session_hdr {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub client_data: cvp_hfi_client, // offset=16
    pub stream_idx: u32, // offset=44
}
unsafe impl Sync for cvp_hfi_msg_session_hdr {}
const _: [(); 48] = [(); core::mem::size_of::<cvp_hfi_msg_session_hdr>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_msg_session_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, client_data)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr, stream_idx)];

// module-local | clang sizeof=296 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_session_hdr_ext {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub client_data: cvp_hfi_client, // offset=16
    pub stream_idx: u32, // offset=44
    pub busy_cycles: u32, // offset=48
    pub total_cycles: u32, // offset=52
    pub hw_cycles: [[u32; 6]; 9], // offset=56
    pub fw_cycles: [u32; 6], // offset=272
}
unsafe impl Sync for cvp_hfi_msg_session_hdr_ext {}
const _: [(); 296] = [(); core::mem::size_of::<cvp_hfi_msg_session_hdr_ext>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_msg_session_hdr_ext>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, client_data)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, stream_idx)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, busy_cycles)];
const _: [(); 52] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, total_cycles)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, hw_cycles)];
const _: [(); 272] = [(); core::mem::offset_of!(cvp_hfi_msg_session_hdr_ext, fw_cycles)];

// module-local | clang sizeof=52 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_session_op_cfg_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub client_data: cvp_hfi_client, // offset=16
    pub stream_idx: u32, // offset=44
    pub op_conf_id: u32, // offset=48
}
unsafe impl Sync for cvp_hfi_msg_session_op_cfg_packet {}
const _: [(); 52] = [(); core::mem::size_of::<cvp_hfi_msg_session_op_cfg_packet>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_hfi_msg_session_op_cfg_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, client_data)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, stream_idx)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_msg_session_op_cfg_packet, op_conf_id)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_debug_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub msg_type: u32, // offset=8
    pub msg_size: u32, // offset=12
    pub time_stamp_hi: u32, // offset=16
    pub time_stamp_lo: u32, // offset=20
    pub rg_msg_data: [u8; 0], // offset=24
}
unsafe impl Sync for cvp_hfi_msg_sys_debug_packet {}
const _: [(); 24] = [(); core::mem::size_of::<cvp_hfi_msg_sys_debug_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_debug_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, msg_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, msg_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, time_stamp_hi)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, time_stamp_lo)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_debug_packet, rg_msg_data)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_init_done_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub error_type: u32, // offset=8
    pub num_properties: u32, // offset=12
    pub rg_property_data: [u32; 0], // offset=16
}
unsafe impl Sync for cvp_hfi_msg_sys_init_done_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_msg_sys_init_done_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_init_done_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_init_done_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_init_done_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_init_done_packet, error_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_init_done_packet, num_properties)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_init_done_packet, rg_property_data)];

// module-local | clang sizeof=524 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_property_info_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub num_properties: u32, // offset=8
    pub rg_property_data: [u32; 128], // offset=12
}
unsafe impl Sync for cvp_hfi_msg_sys_property_info_packet {}
const _: [(); 524] = [(); core::mem::size_of::<cvp_hfi_msg_sys_property_info_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_property_info_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_property_info_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_property_info_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_property_info_packet, num_properties)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_property_info_packet, rg_property_data)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_session_abort_done_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
}
unsafe impl Sync for cvp_hfi_msg_sys_session_abort_done_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_msg_sys_session_abort_done_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_session_abort_done_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_abort_done_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_abort_done_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_abort_done_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_abort_done_packet, error_type)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_session_ctrl_done_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub client_data: cvp_hfi_client, // offset=16
}
unsafe impl Sync for cvp_hfi_msg_sys_session_ctrl_done_packet {}
const _: [(); 44] = [(); core::mem::size_of::<cvp_hfi_msg_sys_session_ctrl_done_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_session_ctrl_done_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_ctrl_done_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_ctrl_done_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_ctrl_done_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_ctrl_done_packet, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_ctrl_done_packet, client_data)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_session_end_done_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
}
unsafe impl Sync for cvp_hfi_msg_sys_session_end_done_packet {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_hfi_msg_sys_session_end_done_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_session_end_done_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_end_done_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_end_done_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_end_done_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_end_done_packet, error_type)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_msg_sys_session_init_done_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub error_type: u32, // offset=12
    pub num_properties: u32, // offset=16
    pub rg_property_data: [u32; 0], // offset=20
}
unsafe impl Sync for cvp_hfi_msg_sys_session_init_done_packet {}
const _: [(); 20] = [(); core::mem::size_of::<cvp_hfi_msg_sys_session_init_done_packet>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_msg_sys_session_init_done_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, error_type)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, num_properties)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_msg_sys_session_init_done_packet, rg_property_data)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_ops {
    pub hfi_device_data: *mut core::ffi::c_void, // offset=0
    pub core_init: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=8
    pub core_release: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=16
    pub core_trigger_ssr: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=24
    pub session_init: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> i32>, // offset=32
    pub session_end: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=40
    pub session_start: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, // offset=48
    pub session_stop: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, // offset=56
    pub session_abort: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=64
    pub session_set_buffers: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32) -> i32>, // offset=72
    pub session_release_buffers: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=80
    pub session_send: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut eva_kmd_hfi_packet) -> i32>, // offset=88
    pub session_flush: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>, // offset=96
    pub scale_clocks: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32) -> i32>, // offset=104
    pub vote_bus: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut bus_info, u64) -> i32>, // offset=112
    pub get_fw_info: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut cvp_hal_fw_info) -> i32>, // offset=120
    pub session_clean: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=128
    pub get_core_capabilities: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=136
    pub suspend: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=144
    pub resume: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=152
    pub flush_debug_queue: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=160
    pub noc_error_info: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=168
    pub validate_session: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *const u8) -> i32>, // offset=176
    pub pm_qos_update: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=184
    pub debug_hook: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=192
}
unsafe impl Sync for cvp_hfi_ops {}
const _: [(); 200] = [(); core::mem::size_of::<cvp_hfi_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hfi_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_ops, hfi_device_data)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_ops, core_init)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_ops, core_release)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_ops, core_trigger_ssr)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_ops, session_init)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_ops, session_end)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_ops, session_start)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_hfi_ops, session_stop)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_hfi_ops, session_abort)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_hfi_ops, session_set_buffers)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_hfi_ops, session_release_buffers)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_hfi_ops, session_send)];
const _: [(); 96] = [(); core::mem::offset_of!(cvp_hfi_ops, session_flush)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_hfi_ops, scale_clocks)];
const _: [(); 112] = [(); core::mem::offset_of!(cvp_hfi_ops, vote_bus)];
const _: [(); 120] = [(); core::mem::offset_of!(cvp_hfi_ops, get_fw_info)];
const _: [(); 128] = [(); core::mem::offset_of!(cvp_hfi_ops, session_clean)];
const _: [(); 136] = [(); core::mem::offset_of!(cvp_hfi_ops, get_core_capabilities)];
const _: [(); 144] = [(); core::mem::offset_of!(cvp_hfi_ops, suspend)];
const _: [(); 152] = [(); core::mem::offset_of!(cvp_hfi_ops, resume)];
const _: [(); 160] = [(); core::mem::offset_of!(cvp_hfi_ops, flush_debug_queue)];
const _: [(); 168] = [(); core::mem::offset_of!(cvp_hfi_ops, noc_error_info)];
const _: [(); 176] = [(); core::mem::offset_of!(cvp_hfi_ops, validate_session)];
const _: [(); 184] = [(); core::mem::offset_of!(cvp_hfi_ops, pm_qos_update)];
const _: [(); 192] = [(); core::mem::offset_of!(cvp_hfi_ops, debug_hook)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_packet_header {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
}
unsafe impl Sync for cvp_hfi_packet_header {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hfi_packet_header>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_packet_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_packet_header, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_packet_header, packet_type)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_packetization_ops {
    pub sys_init: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_init_packet, u32) -> i32>, // offset=0
    pub sys_pc_prep: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_pc_prep_packet) -> i32>, // offset=8
    pub sys_power_control: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_property_packet, u32) -> i32>, // offset=16
    pub sys_set_resource: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_resource_packet, *mut cvp_resource_hdr, *mut core::ffi::c_void) -> i32>, // offset=24
    pub sys_debug_config: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_property_packet, u32) -> i32>, // offset=32
    pub sys_coverage_config: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_property_packet, u32) -> i32>, // offset=40
    pub sys_set_idle_indicator: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_property_packet, u32) -> i32>, // offset=48
    pub sys_release_resource: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_release_resource_packet, *mut cvp_resource_hdr) -> i32>, // offset=56
    pub sys_image_version: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_get_property_packet) -> i32>, // offset=64
    pub sys_ubwc_config: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_set_property_packet, *mut msm_cvp_ubwc_config_data) -> i32>, // offset=72
    pub ssr_cmd: Option<unsafe extern "C" fn(u32, *mut cvp_hfi_cmd_sys_test_ssr_packet) -> i32>, // offset=80
    pub session_init: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_sys_session_init_packet, *mut cvp_hal_session) -> i32>, // offset=88
    pub session_cmd: Option<unsafe extern "C" fn(*mut cvp_hal_session_cmd_pkt, i32, *mut cvp_hal_session) -> i32>, // offset=96
    pub session_cmd_ktid: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_session_hdr, i32, *mut cvp_hal_session, u64) -> i32>, // offset=104
    pub session_set_buffers: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut cvp_hal_session, u32, u32) -> i32>, // offset=112
    pub session_release_buffers: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut cvp_hal_session) -> i32>, // offset=120
    pub session_get_buf_req: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_session_get_property_packet, *mut cvp_hal_session) -> i32>, // offset=128
    pub session_sync_process: Option<unsafe extern "C" fn(*mut cvp_hfi_cmd_session_sync_process_packet, *mut cvp_hal_session) -> i32>, // offset=136
    pub session_send: Option<unsafe extern "C" fn(*mut eva_kmd_hfi_packet, *mut cvp_hal_session, *mut eva_kmd_hfi_packet) -> i32>, // offset=144
}
unsafe impl Sync for cvp_hfi_packetization_ops {}
const _: [(); 152] = [(); core::mem::size_of::<cvp_hfi_packetization_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hfi_packetization_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_init)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_pc_prep)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_power_control)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_set_resource)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_debug_config)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_coverage_config)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_set_idle_indicator)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_release_resource)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_image_version)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, sys_ubwc_config)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, ssr_cmd)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_init)];
const _: [(); 96] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_cmd)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_cmd_ktid)];
const _: [(); 112] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_set_buffers)];
const _: [(); 120] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_release_buffers)];
const _: [(); 128] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_get_buf_req)];
const _: [(); 136] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_sync_process)];
const _: [(); 144] = [(); core::mem::offset_of!(cvp_hfi_packetization_ops, session_send)];

// module-local | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_queue_header {
    pub qhdr_status: u32, // offset=0
    pub qhdr_start_addr: u32, // offset=4
    pub qhdr_type: u32, // offset=8
    pub qhdr_q_size: u32, // offset=12
    pub qhdr_pkt_size: u32, // offset=16
    pub qhdr_pkt_drop_cnt: u32, // offset=20
    pub qhdr_rx_wm: u32, // offset=24
    pub qhdr_tx_wm: u32, // offset=28
    pub qhdr_rx_req: u32, // offset=32
    pub qhdr_tx_req: u32, // offset=36
    pub qhdr_rx_irq_status: u32, // offset=40
    pub qhdr_tx_irq_status: u32, // offset=44
    pub qhdr_read_idx: u32, // offset=48
    pub qhdr_write_idx: u32, // offset=52
}
unsafe impl Sync for cvp_hfi_queue_header {}
const _: [(); 56] = [(); core::mem::size_of::<cvp_hfi_queue_header>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_queue_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_status)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_start_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_type)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_q_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_pkt_size)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_pkt_drop_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_rx_wm)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_tx_wm)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_rx_req)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_tx_req)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_rx_irq_status)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_tx_irq_status)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_read_idx)];
const _: [(); 52] = [(); core::mem::offset_of!(cvp_hfi_queue_header, qhdr_write_idx)];

// module-local | clang sizeof=288 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_queue_table_header {
    pub qtbl_version: u32, // offset=0
    pub qtbl_size: u32, // offset=4
    pub qtbl_qhdr0_offset: u32, // offset=8
    pub qtbl_qhdr_size: u32, // offset=12
    pub qtbl_num_q: u32, // offset=16
    pub qtbl_num_active_q: u32, // offset=20
    pub device_addr: *mut core::ffi::c_void, // offset=24
    pub name: [u8; 256], // offset=32
}
unsafe impl Sync for cvp_hfi_queue_table_header {}
const _: [(); 288] = [(); core::mem::size_of::<cvp_hfi_queue_table_header>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_hfi_queue_table_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_version)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_size)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_qhdr0_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_qhdr_size)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_num_q)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, qtbl_num_active_q)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, device_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_hfi_queue_table_header, name)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_resource_subcache_type {
    pub size: u32, // offset=0
    pub sc_id: u32, // offset=4
}
unsafe impl Sync for cvp_hfi_resource_subcache_type {}
const _: [(); 8] = [(); core::mem::size_of::<cvp_hfi_resource_subcache_type>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_resource_subcache_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_resource_subcache_type, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_resource_subcache_type, sc_id)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_resource_syscache_info_type {
    pub num_entries: u32, // offset=0
    pub rg_subcache_entries: [cvp_hfi_resource_subcache_type; 0], // offset=4
}
unsafe impl Sync for cvp_hfi_resource_syscache_info_type {}
const _: [(); 4] = [(); core::mem::size_of::<cvp_hfi_resource_syscache_info_type>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_resource_syscache_info_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_resource_syscache_info_type, num_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_resource_syscache_info_type, rg_subcache_entries)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_hfi_sfr_struct {
    pub bufSize: u32, // offset=0
    pub rg_data: [u8; 0], // offset=4
}
unsafe impl Sync for cvp_hfi_sfr_struct {}
const _: [(); 4] = [(); core::mem::size_of::<cvp_hfi_sfr_struct>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_hfi_sfr_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_hfi_sfr_struct, bufSize)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_hfi_sfr_struct, rg_data)];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_iface_q_info {
    pub hfi_lock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub q_hdr: *mut core::ffi::c_void, // offset=8
    pub q_array: cvp_mem_addr, // offset=16
}
unsafe impl Sync for cvp_iface_q_info {}
const _: [(); 168] = [(); core::mem::size_of::<cvp_iface_q_info>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_iface_q_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_iface_q_info, hfi_lock)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_iface_q_info, q_hdr)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_iface_q_info, q_array)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_internal_buf {
    pub list: list_head, // offset=0
    pub fd: i32, // offset=16
    pub size: u32, // offset=20
    pub offset: u32, // offset=24
    pub r#type: u32, // offset=28
    pub index: u32, // offset=32
    _pad_0: [u8; 4],
    pub ktid: u64, // offset=40
    pub ownership: u32, // offset=48
    _pad_1: [u8; 4],
    pub smem: *mut msm_cvp_smem, // offset=56
}
unsafe impl Sync for cvp_internal_buf {}
const _: [(); 64] = [(); core::mem::size_of::<cvp_internal_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_internal_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_internal_buf, list)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_internal_buf, fd)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_internal_buf, size)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_internal_buf, offset)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_internal_buf, r#type)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_internal_buf, index)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_internal_buf, ktid)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_internal_buf, ownership)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_internal_buf, smem)];

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_ipc_msg {
    pub r#type: u32, // offset=0
    pub ver: u32, // offset=4
    pub len: u32, // offset=8
    pub resv: u32, // offset=12
    pub data: [u32; 16], // offset=16
}
unsafe impl Sync for cvp_ipc_msg {}
const _: [(); 80] = [(); core::mem::size_of::<cvp_ipc_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_ipc_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_ipc_msg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_ipc_msg, ver)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_ipc_msg, len)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_ipc_msg, resv)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_ipc_msg, data)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_kmem_cache {
    pub cache: *mut kmem_cache, // offset=0
    pub nr_objs: atomic_t, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for cvp_kmem_cache {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_kmem_cache>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_kmem_cache>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_kmem_cache, cache)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_kmem_cache, nr_objs)];

// module-local | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_mem_addr {
    pub align_device_addr: u32, // offset=0
    _pad_0: [u8; 4],
    pub align_virtual_addr: *mut u8, // offset=8
    pub mem_size: u32, // offset=16
    _pad_1: [u8; 4],
    pub mem_data: msm_cvp_smem, // offset=24
}
unsafe impl Sync for cvp_mem_addr {}
const _: [(); 152] = [(); core::mem::size_of::<cvp_mem_addr>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_mem_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_mem_addr, align_device_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_mem_addr, align_virtual_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_mem_addr, mem_size)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_mem_addr, mem_data)];

// module-local | clang sizeof=432 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_msgq_drv {
    pub ipc_lock: mutex, // offset=0
    pub config: cvp_gh_msgq_config, // offset=24
    pub receiver_thread: *mut task_struct, // offset=64
    pub completions: [completion; 6], // offset=72
    pub pending_local_cmd: cvp_ipc_msg, // offset=264
    pub pending_remote_rsp: cvp_ipc_msg, // offset=344
    pub ops: *mut cvp_msgq_ops, // offset=424
}
unsafe impl Sync for cvp_msgq_drv {}
const _: [(); 432] = [(); core::mem::size_of::<cvp_msgq_drv>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_msgq_drv>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_msgq_drv, ipc_lock)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_msgq_drv, config)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_msgq_drv, receiver_thread)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_msgq_drv, completions)];
const _: [(); 264] = [(); core::mem::offset_of!(cvp_msgq_drv, pending_local_cmd)];
const _: [(); 344] = [(); core::mem::offset_of!(cvp_msgq_drv, pending_remote_rsp)];
const _: [(); 424] = [(); core::mem::offset_of!(cvp_msgq_drv, ops)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_msgq_ops {
    pub msgq_init: Option<unsafe extern "C" fn(*mut cvp_msgq_drv) -> i32>, // offset=0
    pub msgq_send: Option<unsafe extern "C" fn(*mut cvp_msgq_drv, *mut core::ffi::c_void, u64) -> i32>, // offset=8
    pub msgq_receive: Option<unsafe extern "C" fn(*mut cvp_msgq_drv) -> i32>, // offset=16
    pub msgq_deinit: Option<unsafe extern "C" fn(*mut cvp_msgq_drv) -> i32>, // offset=24
}
unsafe impl Sync for cvp_msgq_ops {}
const _: [(); 32] = [(); core::mem::size_of::<cvp_msgq_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_msgq_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_msgq_ops, msgq_init)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_msgq_ops, msgq_send)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_msgq_ops, msgq_receive)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_msgq_ops, msgq_deinit)];

// module-local | clang sizeof=2220 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_noc_log {
    pub used: u32, // offset=0
    pub err_ctrl_swid_low: u32, // offset=4
    pub err_ctrl_swid_high: u32, // offset=8
    pub err_ctrl_mainctl_low: u32, // offset=12
    pub err_ctrl_errvld_low: u32, // offset=16
    pub err_ctrl_errclr_low: u32, // offset=20
    pub err_ctrl_errlog0_low: u32, // offset=24
    pub err_ctrl_errlog0_high: u32, // offset=28
    pub err_ctrl_errlog1_low: u32, // offset=32
    pub err_ctrl_errlog1_high: u32, // offset=36
    pub err_ctrl_errlog2_low: u32, // offset=40
    pub err_ctrl_errlog2_high: u32, // offset=44
    pub err_ctrl_errlog3_low: u32, // offset=48
    pub err_ctrl_errlog3_high: u32, // offset=52
    pub err_core_swid_low: u32, // offset=56
    pub err_core_swid_high: u32, // offset=60
    pub err_core_mainctl_low: u32, // offset=64
    pub err_core_errvld_low: u32, // offset=68
    pub err_core_errclr_low: u32, // offset=72
    pub err_core_errlog0_low: u32, // offset=76
    pub err_core_errlog0_high: u32, // offset=80
    pub err_core_errlog1_low: u32, // offset=84
    pub err_core_errlog1_high: u32, // offset=88
    pub err_core_errlog2_low: u32, // offset=92
    pub err_core_errlog2_high: u32, // offset=96
    pub err_core_errlog3_low: u32, // offset=100
    pub err_core_errlog3_high: u32, // offset=104
    pub arp_test_bus: [u32; 16], // offset=108
    pub dma_test_bus: [u32; 512], // offset=172
}
unsafe impl Sync for cvp_noc_log {}
const _: [(); 2220] = [(); core::mem::size_of::<cvp_noc_log>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_noc_log>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_noc_log, used)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_swid_low)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_swid_high)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_mainctl_low)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errvld_low)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errclr_low)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog0_low)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog0_high)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog1_low)];
const _: [(); 36] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog1_high)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog2_low)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog2_high)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog3_low)];
const _: [(); 52] = [(); core::mem::offset_of!(cvp_noc_log, err_ctrl_errlog3_high)];
const _: [(); 56] = [(); core::mem::offset_of!(cvp_noc_log, err_core_swid_low)];
const _: [(); 60] = [(); core::mem::offset_of!(cvp_noc_log, err_core_swid_high)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_noc_log, err_core_mainctl_low)];
const _: [(); 68] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errvld_low)];
const _: [(); 72] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errclr_low)];
const _: [(); 76] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog0_low)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog0_high)];
const _: [(); 84] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog1_low)];
const _: [(); 88] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog1_high)];
const _: [(); 92] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog2_low)];
const _: [(); 96] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog2_high)];
const _: [(); 100] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog3_low)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_noc_log, err_core_errlog3_high)];
const _: [(); 108] = [(); core::mem::offset_of!(cvp_noc_log, arp_test_bus)];
const _: [(); 172] = [(); core::mem::offset_of!(cvp_noc_log, dma_test_bus)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_oob_pool {
    pub lock: mutex, // offset=0
    pub allocated: bool, // offset=24
    _pad_0: [u8; 3],
    pub used_bitmap: u32, // offset=28
    pub bufs: [*mut eva_kmd_oob_wncc; 8], // offset=32
}
unsafe impl Sync for cvp_oob_pool {}
const _: [(); 96] = [(); core::mem::size_of::<cvp_oob_pool>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_oob_pool>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_oob_pool, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_oob_pool, allocated)];
const _: [(); 28] = [(); core::mem::offset_of!(cvp_oob_pool, used_bitmap)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_oob_pool, bufs)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_pm_qos {
    pub silver_count: u32, // offset=0
    pub latency_us: u32, // offset=4
    pub off_vote_cnt: u32, // offset=8
    pub lock: spinlock, // offset=12
    pub silver_cores: [i32; 2], // offset=16
    pub pm_qos_hdls: *mut dev_pm_qos_request, // offset=24
}
unsafe impl Sync for cvp_pm_qos {}
const _: [(); 32] = [(); core::mem::size_of::<cvp_pm_qos>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_pm_qos>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_pm_qos, silver_count)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_pm_qos, latency_us)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_pm_qos, off_vote_cnt)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_pm_qos, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_pm_qos, silver_cores)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_pm_qos, pm_qos_hdls)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_power_level {
    pub core_sum: u64, // offset=0
    pub op_core_sum: u64, // offset=8
    pub bw_sum: u64, // offset=16
}
unsafe impl Sync for cvp_power_level {}
const _: [(); 24] = [(); core::mem::size_of::<cvp_power_level>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_power_level>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_power_level, core_sum)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_power_level, op_core_sum)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_power_level, bw_sum)];

// module-local | clang sizeof=84 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_profile_data {
    pub start: i32, // offset=0
    pub stop: i32, // offset=4
    pub cumulative: i32, // offset=8
    pub name: [u8; 64], // offset=12
    pub sampling: i32, // offset=76
    pub average: i32, // offset=80
}
unsafe impl Sync for cvp_profile_data {}
const _: [(); 84] = [(); core::mem::size_of::<cvp_profile_data>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_profile_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_profile_data, start)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_profile_data, stop)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_profile_data, cumulative)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_profile_data, name)];
const _: [(); 76] = [(); core::mem::offset_of!(cvp_profile_data, sampling)];
const _: [(); 80] = [(); core::mem::offset_of!(cvp_profile_data, average)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_resource_hdr {
    pub resource_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub resource_handle: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cvp_resource_hdr {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_resource_hdr>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_resource_hdr>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_resource_hdr, resource_id)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_resource_hdr, resource_handle)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_session_event {
    pub lock: spinlock, // offset=0
    pub event: u32, // offset=4
    pub wq: wait_queue_head, // offset=8
}
unsafe impl Sync for cvp_session_event {}
const _: [(); 32] = [(); core::mem::size_of::<cvp_session_event>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_session_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_session_event, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_session_event, event)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_session_event, wq)];

// module-local | clang sizeof=312 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_session_msg {
    pub node: list_head, // offset=0
    pub pkt: cvp_hfi_msg_session_hdr_ext, // offset=16
}
unsafe impl Sync for cvp_session_msg {}
const _: [(); 312] = [(); core::mem::size_of::<cvp_session_msg>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_session_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_session_msg, node)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_session_msg, pkt)];

// module-local | clang sizeof=420 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_session_prop {
    pub r#type: u32, // offset=0
    pub kernel_mask: u32, // offset=4
    pub priority: u32, // offset=8
    pub is_secure: u32, // offset=12
    pub dsp_mask: u32, // offset=16
    pub fthread_nr: u32, // offset=20
    pub cycles: [u32; 9], // offset=24
    pub fw_cycles: u32, // offset=60
    pub op_cycles: [u32; 9], // offset=64
    pub fw_op_cycles: u32, // offset=100
    pub ddr_bw: u32, // offset=104
    pub ddr_op_bw: u32, // offset=108
    pub ddr_cache: u32, // offset=112
    pub ddr_op_cache: u32, // offset=116
    pub fps: [u32; 9], // offset=120
    pub dump_offset: u32, // offset=156
    pub dump_size: u32, // offset=160
    pub session_name: [u8; 256], // offset=164
}
unsafe impl Sync for cvp_session_prop {}
const _: [(); 420] = [(); core::mem::size_of::<cvp_session_prop>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_session_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_session_prop, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_session_prop, kernel_mask)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_session_prop, priority)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_session_prop, is_secure)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_session_prop, dsp_mask)];
const _: [(); 20] = [(); core::mem::offset_of!(cvp_session_prop, fthread_nr)];
const _: [(); 24] = [(); core::mem::offset_of!(cvp_session_prop, cycles)];
const _: [(); 60] = [(); core::mem::offset_of!(cvp_session_prop, fw_cycles)];
const _: [(); 64] = [(); core::mem::offset_of!(cvp_session_prop, op_cycles)];
const _: [(); 100] = [(); core::mem::offset_of!(cvp_session_prop, fw_op_cycles)];
const _: [(); 104] = [(); core::mem::offset_of!(cvp_session_prop, ddr_bw)];
const _: [(); 108] = [(); core::mem::offset_of!(cvp_session_prop, ddr_op_bw)];
const _: [(); 112] = [(); core::mem::offset_of!(cvp_session_prop, ddr_cache)];
const _: [(); 116] = [(); core::mem::offset_of!(cvp_session_prop, ddr_op_cache)];
const _: [(); 120] = [(); core::mem::offset_of!(cvp_session_prop, fps)];
const _: [(); 156] = [(); core::mem::offset_of!(cvp_session_prop, dump_offset)];
const _: [(); 160] = [(); core::mem::offset_of!(cvp_session_prop, dump_size)];
const _: [(); 164] = [(); core::mem::offset_of!(cvp_session_prop, session_name)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_session_queue {
    pub lock: spinlock, // offset=0
    pub state: u32, // offset=4
    pub msg_count: u32, // offset=8
    _pad_0: [u8; 4],
    pub msgs: list_head, // offset=16
    pub wq: wait_queue_head, // offset=32
}
unsafe impl Sync for cvp_session_queue {}
const _: [(); 56] = [(); core::mem::size_of::<cvp_session_queue>()];
const _: [(); 8] = [(); core::mem::align_of::<cvp_session_queue>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_session_queue, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_session_queue, state)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_session_queue, msg_count)];
const _: [(); 16] = [(); core::mem::offset_of!(cvp_session_queue, msgs)];
const _: [(); 32] = [(); core::mem::offset_of!(cvp_session_queue, wq)];

// module-local | clang sizeof=56 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct cvp_session_release_buffers_packet {
    pub size: u32, // offset=0
    pub packet_type: u32, // offset=4
    pub session_id: u32, // offset=8
    pub client_data: cvp_hfi_client, // offset=12
    pub kernel_type: u32, // offset=40
    pub buffer_type: u32, // offset=44
    pub num_buffers: u32, // offset=48
    pub buffer_idx: u32, // offset=52
}
unsafe impl Sync for cvp_session_release_buffers_packet {}
const _: [(); 56] = [(); core::mem::size_of::<cvp_session_release_buffers_packet>()];
const _: [(); 1] = [(); core::mem::align_of::<cvp_session_release_buffers_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, size)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, packet_type)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, session_id)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, client_data)];
const _: [(); 40] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, kernel_type)];
const _: [(); 44] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, buffer_type)];
const _: [(); 48] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, num_buffers)];
const _: [(); 52] = [(); core::mem::offset_of!(cvp_session_release_buffers_packet, buffer_idx)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_tzbsp_memprot {
    pub cp_start: u32, // offset=0
    pub cp_size: u32, // offset=4
    pub cp_nonpixel_start: u32, // offset=8
    pub cp_nonpixel_size: u32, // offset=12
}
unsafe impl Sync for cvp_tzbsp_memprot {}
const _: [(); 16] = [(); core::mem::size_of::<cvp_tzbsp_memprot>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_tzbsp_memprot>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_tzbsp_memprot, cp_start)];
const _: [(); 4] = [(); core::mem::offset_of!(cvp_tzbsp_memprot, cp_size)];
const _: [(); 8] = [(); core::mem::offset_of!(cvp_tzbsp_memprot, cp_nonpixel_start)];
const _: [(); 12] = [(); core::mem::offset_of!(cvp_tzbsp_memprot, cp_nonpixel_size)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cvp_vm_resource {
    pub reserved: i32, // offset=0
}
unsafe impl Sync for cvp_vm_resource {}
const _: [(); 4] = [(); core::mem::size_of::<cvp_vm_resource>()];
const _: [(); 4] = [(); core::mem::align_of::<cvp_vm_resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(cvp_vm_resource, reserved)];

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

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_qos_request {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dev_pm_qos_request {}
const _: [(); 72] = [(); core::mem::size_of::<dev_pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_qos_request>()];

// kernel-abi | clang sizeof=1808 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct devfreq {
    _pad_0: [u8; 1808],
}
unsafe impl Sync for devfreq {}
const _: [(); 1808] = [(); core::mem::size_of::<devfreq>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq>()];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct devfreq_dev_profile {
    _pad_0: [u8; 72],
}
unsafe impl Sync for devfreq_dev_profile {}
const _: [(); 72] = [(); core::mem::size_of::<devfreq_dev_profile>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq_dev_profile>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 24],
    pub bus: *const bus_type, // offset=96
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
const _: [(); 96] = [(); core::mem::offset_of!(device, bus)];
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
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 88],
    pub properties: *mut property, // offset=88
    _pad_1: [u8; 112],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];
const _: [(); 88] = [(); core::mem::offset_of!(device_node, properties)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    pub size: u64, // offset=0
    pub file: *mut file, // offset=8
    _pad_0: [u8; 56],
    pub name: *const u8, // offset=72
    _pad_1: [u8; 152],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_buf, size)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf, file)];
const _: [(); 72] = [(); core::mem::offset_of!(dma_buf, name)];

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

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_heap { _opaque: [u8; 0] }
unsafe impl Sync for dma_heap {}

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct driver_name {
    pub status: u32, // offset=0
    pub name: [u8; 16], // offset=4
}
unsafe impl Sync for driver_name {}
const _: [(); 20] = [(); core::mem::size_of::<driver_name>()];
const _: [(); 4] = [(); core::mem::align_of::<driver_name>()];
const _: [(); 0] = [(); core::mem::offset_of!(driver_name, status)];
const _: [(); 4] = [(); core::mem::offset_of!(driver_name, name)];

// kernel-abi | clang sizeof=2248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union eva_data_t {
    pub hfi_pkt: eva_kmd_hfi_packet,
    pub hfi_synx_pkt: eva_kmd_hfi_synx_packet,
    pub hfi_fence_pkt: eva_kmd_hfi_fence_packet,
    pub frame_id: u64,
    pub sys_properties: eva_kmd_sys_properties,
    pub session: eva_kmd_session_info,
    pub regbuf: eva_kmd_buffer,
    pub unregbuf: eva_kmd_buffer,
    pub session_ctrl: eva_kmd_session_control,
    pub _kforge_size_pad: [u8; 2248],
}
unsafe impl Sync for eva_data_t {}
const _: [(); 2248] = [(); core::mem::size_of::<eva_data_t>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_data_t>()];

// kernel-abi | clang sizeof=2264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_arg {
    pub r#type: u32, // offset=0
    pub buf_offset: u32, // offset=4
    pub buf_num: u32, // offset=8
    _pad_0: [u8; 4],
    pub data: eva_data_t, // offset=16
}
unsafe impl Sync for eva_kmd_arg {}
const _: [(); 2264] = [(); core::mem::size_of::<eva_kmd_arg>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_kmd_arg>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_arg, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_arg, buf_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(eva_kmd_arg, buf_num)];
const _: [(); 16] = [(); core::mem::offset_of!(eva_kmd_arg, data)];

// kernel-abi | clang sizeof=48 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_buffer {
    pub index: u32, // offset=0
    pub r#type: u32, // offset=4
    pub fd: u32, // offset=8
    pub size: u32, // offset=12
    pub offset: u32, // offset=16
    pub pixelformat: u32, // offset=20
    pub flags: u32, // offset=24
    pub reserved: [u32; 5], // offset=28
}
unsafe impl Sync for eva_kmd_buffer {}
const _: [(); 48] = [(); core::mem::size_of::<eva_kmd_buffer>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_buffer, index)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_buffer, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(eva_kmd_buffer, fd)];
const _: [(); 12] = [(); core::mem::offset_of!(eva_kmd_buffer, size)];
const _: [(); 16] = [(); core::mem::offset_of!(eva_kmd_buffer, offset)];
const _: [(); 20] = [(); core::mem::offset_of!(eva_kmd_buffer, pixelformat)];
const _: [(); 24] = [(); core::mem::offset_of!(eva_kmd_buffer, flags)];
const _: [(); 28] = [(); core::mem::offset_of!(eva_kmd_buffer, reserved)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_fence {
    pub h_synx: u32, // offset=0
}
unsafe impl Sync for eva_kmd_fence {}
const _: [(); 4] = [(); core::mem::size_of::<eva_kmd_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_fence, h_synx)];

// kernel-abi | clang sizeof=2224 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_hfi_fence_packet {
    _pad_0: [u8; 1960],
    pub fence_data: [u32; 64], // offset=1960
    pub frame_id: u64, // offset=2216
}
unsafe impl Sync for eva_kmd_hfi_fence_packet {}
const _: [(); 2224] = [(); core::mem::size_of::<eva_kmd_hfi_fence_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_kmd_hfi_fence_packet>()];
const _: [(); 1960] = [(); core::mem::offset_of!(eva_kmd_hfi_fence_packet, fence_data)];
const _: [(); 2216] = [(); core::mem::offset_of!(eva_kmd_hfi_fence_packet, frame_id)];

// kernel-abi | clang sizeof=1968 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_hfi_packet {
    pub pkt_data: [u32; 490], // offset=0
    pub oob_buf: *mut core::ffi::c_void, // offset=1960
}
unsafe impl Sync for eva_kmd_hfi_packet {}
const _: [(); 1968] = [(); core::mem::size_of::<eva_kmd_hfi_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_kmd_hfi_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_hfi_packet, pkt_data)];
const _: [(); 1960] = [(); core::mem::offset_of!(eva_kmd_hfi_packet, oob_buf)];

// kernel-abi | clang sizeof=2248 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_hfi_synx_packet {
    pub pkt_data: [u32; 490], // offset=0
    pub fence_data: [u32; 70], // offset=1960
    pub oob_buf: *mut eva_kmd_oob_buf, // offset=2240
}
unsafe impl Sync for eva_kmd_hfi_synx_packet {}
const _: [(); 2248] = [(); core::mem::size_of::<eva_kmd_hfi_synx_packet>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_kmd_hfi_synx_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_hfi_synx_packet, pkt_data)];
const _: [(); 1960] = [(); core::mem::offset_of!(eva_kmd_hfi_synx_packet, fence_data)];
const _: [(); 2240] = [(); core::mem::offset_of!(eva_kmd_hfi_synx_packet, oob_buf)];

// module-local | clang sizeof=131068 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_oob_buf {
    pub oob_type: u32, // offset=0
    pub wncc: eva_kmd_oob_wncc, // offset=4
}
unsafe impl Sync for eva_kmd_oob_buf {}
const _: [(); 131068] = [(); core::mem::size_of::<eva_kmd_oob_buf>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_oob_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_oob_buf, oob_type)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_oob_buf, wncc)];

// module-local | clang sizeof=131064 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_oob_wncc {
    pub metadata_bufs_offset: u32, // offset=0
    pub num_layers: u32, // offset=4
    pub layers: [eva_kmd_wncc_layer; 4], // offset=8
}
unsafe impl Sync for eva_kmd_oob_wncc {}
const _: [(); 131064] = [(); core::mem::size_of::<eva_kmd_oob_wncc>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_oob_wncc>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_oob_wncc, metadata_bufs_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_oob_wncc, num_layers)];
const _: [(); 8] = [(); core::mem::offset_of!(eva_kmd_oob_wncc, layers)];

// kernel-abi | clang sizeof=36 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_session_control {
    pub ctrl_type: u32, // offset=0
    pub ctrl_data: [u32; 8], // offset=4
}
unsafe impl Sync for eva_kmd_session_control {}
const _: [(); 36] = [(); core::mem::size_of::<eva_kmd_session_control>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_session_control>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_session_control, ctrl_type)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_session_control, ctrl_data)];

// kernel-abi | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_session_info {
    pub session_id: u32, // offset=0
    pub reserved: [u32; 10], // offset=4
}
unsafe impl Sync for eva_kmd_session_info {}
const _: [(); 44] = [(); core::mem::size_of::<eva_kmd_session_info>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_session_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_session_info, session_id)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_session_info, reserved)];

// kernel-abi | clang sizeof=516 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_sys_properties {
    pub prop_num: u32, // offset=0
    pub prop_data: [eva_kmd_sys_property; 64], // offset=4
}
unsafe impl Sync for eva_kmd_sys_properties {}
const _: [(); 516] = [(); core::mem::size_of::<eva_kmd_sys_properties>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_sys_properties>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_sys_properties, prop_num)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_sys_properties, prop_data)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_sys_property {
    pub prop_type: u32, // offset=0
    pub data: u32, // offset=4
}
unsafe impl Sync for eva_kmd_sys_property {}
const _: [(); 8] = [(); core::mem::size_of::<eva_kmd_sys_property>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_sys_property>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_sys_property, prop_type)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_sys_property, data)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_wncc_addr {
    pub buffer_id: u32, // offset=0
    pub offset: u32, // offset=4
}
unsafe impl Sync for eva_kmd_wncc_addr {}
const _: [(); 8] = [(); core::mem::size_of::<eva_kmd_wncc_addr>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_wncc_addr>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_wncc_addr, buffer_id)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_wncc_addr, offset)];

// module-local | clang sizeof=32764 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_kmd_wncc_layer {
    pub num_addrs: u32, // offset=0
    pub addrs: [eva_kmd_wncc_addr; 4095], // offset=4
}
unsafe impl Sync for eva_kmd_wncc_layer {}
const _: [(); 32764] = [(); core::mem::size_of::<eva_kmd_wncc_layer>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_kmd_wncc_layer>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_kmd_wncc_layer, num_addrs)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_kmd_wncc_layer, addrs)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct eva_kmd_wncc_metadata {
    _pad_0: [u8; 16],
}
unsafe impl Sync for eva_kmd_wncc_metadata {}
impl eva_kmd_wncc_metadata {
    #[inline(always)]
    pub const unsafe fn __bf_get_aff_coeff_0(this: *const Self) -> i64 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 13) - 1))) as u64;
        let __sv = ((__v << 51) as i64) >> 51;
        __sv as i64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aff_coeff_0(this: *mut Self, __val: i64) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 13) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 13) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_aff_coeff_1(this: *const Self) -> i64 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 13) - 1))) as u64;
        let __sv = ((__v << 51) as i64) >> 51;
        __sv as i64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aff_coeff_1(this: *mut Self, __val: i64) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 13) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 13) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_aff_coeff_2(this: *const Self) -> i64 {
        let __p = (this as *const u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 13) - 1))) as u64;
        let __sv = ((__v << 51) as i64) >> 51;
        __sv as i64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aff_coeff_2(this: *mut Self, __val: i64) {
        let __p = (this as *mut u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 13) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 13) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_aff_coeff_3(this: *const Self) -> i64 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 13) - 1))) as u64;
        let __sv = ((__v << 51) as i64) >> 51;
        __sv as i64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_aff_coeff_3(this: *mut Self, __val: i64) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 13) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 13) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_iova_lsb(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 22) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_iova_lsb(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 22) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 22) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_iova_msb(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 10) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_iova_msb(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 10) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 10) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_loc_x_dec(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 12) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_loc_x_dec(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 12) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 12) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_loc_x_frac(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 9) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_loc_x_frac(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_loc_y_dec(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 12) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_loc_y_dec(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 12) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 12) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_loc_y_frac(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 9) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_loc_y_frac(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_scale_idx(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 2) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_scale_idx(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<eva_kmd_wncc_metadata>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_kmd_wncc_metadata>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_mem_remote {
    pub r#type: u32, // offset=0
    pub size: u32, // offset=4
    pub fd: u32, // offset=8
    pub offset: u32, // offset=12
    pub index: u32, // offset=16
    pub iova: u32, // offset=20
    pub dsp_remote_map: u32, // offset=24
    _pad_0: [u8; 4],
    pub v_dsp_addr: u64, // offset=32
}
unsafe impl Sync for eva_mem_remote {}
const _: [(); 40] = [(); core::mem::size_of::<eva_mem_remote>()];
const _: [(); 8] = [(); core::mem::align_of::<eva_mem_remote>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_mem_remote, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_mem_remote, size)];
const _: [(); 8] = [(); core::mem::offset_of!(eva_mem_remote, fd)];
const _: [(); 12] = [(); core::mem::offset_of!(eva_mem_remote, offset)];
const _: [(); 16] = [(); core::mem::offset_of!(eva_mem_remote, index)];
const _: [(); 20] = [(); core::mem::offset_of!(eva_mem_remote, iova)];
const _: [(); 24] = [(); core::mem::offset_of!(eva_mem_remote, dsp_remote_map)];
const _: [(); 32] = [(); core::mem::offset_of!(eva_mem_remote, v_dsp_addr)];

// module-local | clang sizeof=56 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct eva_power_req {
    pub clock_fdu: u32, // offset=0
    pub clock_ica: u32, // offset=4
    pub clock_od: u32, // offset=8
    pub clock_mpu: u32, // offset=12
    pub clock_fw: u32, // offset=16
    pub bw_ddr: u32, // offset=20
    pub bw_sys_cache: u32, // offset=24
    pub op_clock_fdu: u32, // offset=28
    pub op_clock_ica: u32, // offset=32
    pub op_clock_od: u32, // offset=36
    pub op_clock_mpu: u32, // offset=40
    pub op_clock_fw: u32, // offset=44
    pub op_bw_ddr: u32, // offset=48
    pub op_bw_sys_cache: u32, // offset=52
}
unsafe impl Sync for eva_power_req {}
const _: [(); 56] = [(); core::mem::size_of::<eva_power_req>()];
const _: [(); 4] = [(); core::mem::align_of::<eva_power_req>()];
const _: [(); 0] = [(); core::mem::offset_of!(eva_power_req, clock_fdu)];
const _: [(); 4] = [(); core::mem::offset_of!(eva_power_req, clock_ica)];
const _: [(); 8] = [(); core::mem::offset_of!(eva_power_req, clock_od)];
const _: [(); 12] = [(); core::mem::offset_of!(eva_power_req, clock_mpu)];
const _: [(); 16] = [(); core::mem::offset_of!(eva_power_req, clock_fw)];
const _: [(); 20] = [(); core::mem::offset_of!(eva_power_req, bw_ddr)];
const _: [(); 24] = [(); core::mem::offset_of!(eva_power_req, bw_sys_cache)];
const _: [(); 28] = [(); core::mem::offset_of!(eva_power_req, op_clock_fdu)];
const _: [(); 32] = [(); core::mem::offset_of!(eva_power_req, op_clock_ica)];
const _: [(); 36] = [(); core::mem::offset_of!(eva_power_req, op_clock_od)];
const _: [(); 40] = [(); core::mem::offset_of!(eva_power_req, op_clock_mpu)];
const _: [(); 44] = [(); core::mem::offset_of!(eva_power_req, op_clock_fw)];
const _: [(); 48] = [(); core::mem::offset_of!(eva_power_req, op_bw_ddr)];
const _: [(); 52] = [(); core::mem::offset_of!(eva_power_req, op_bw_sys_cache)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_get_hlos_pid {
    pub hlos_pid: i32, // offset=0
}
unsafe impl Sync for fastrpc_dev_get_hlos_pid {}
const _: [(); 4] = [(); core::mem::size_of::<fastrpc_dev_get_hlos_pid>()];
const _: [(); 4] = [(); core::mem::align_of::<fastrpc_dev_get_hlos_pid>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_get_hlos_pid, hlos_pid)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_map_dma {
    pub buf: *mut dma_buf, // offset=0
    pub attrs: u32, // offset=8
    _pad_0: [u8; 4],
    pub size: u64, // offset=16
    pub v_dsp_addr: u64, // offset=24
}
unsafe impl Sync for fastrpc_dev_map_dma {}
const _: [(); 32] = [(); core::mem::size_of::<fastrpc_dev_map_dma>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dev_map_dma>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, buf)];
const _: [(); 8] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, attrs)];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, size)];
const _: [(); 24] = [(); core::mem::offset_of!(fastrpc_dev_map_dma, v_dsp_addr)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_dev_unmap_dma {
    pub buf: *mut dma_buf, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for fastrpc_dev_unmap_dma {}
const _: [(); 16] = [(); core::mem::size_of::<fastrpc_dev_unmap_dma>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_dev_unmap_dma>()];
const _: [(); 0] = [(); core::mem::offset_of!(fastrpc_dev_unmap_dma, buf)];

// kernel-abi | clang sizeof=864 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct fastrpc_device {
    _pad_0: [u8; 840],
    pub handle: i32, // offset=840
    _pad_1: [u8; 20],
}
unsafe impl Sync for fastrpc_device {}
const _: [(); 864] = [(); core::mem::size_of::<fastrpc_device>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_device>()];
const _: [(); 840] = [(); core::mem::offset_of!(fastrpc_device, handle)];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fastrpc_driver {
    _pad_0: [u8; 16],
    pub driver: device_driver, // offset=16
    _pad_1: [u8; 8],
    pub handle: i32, // offset=176
    _pad_2: [u8; 4],
    pub probe: Option<unsafe extern "C" fn(*mut fastrpc_device) -> i32>, // offset=184
    pub callback: Option<unsafe extern "C" fn(*mut fastrpc_device, u32) -> i32>, // offset=192
}
unsafe impl Sync for fastrpc_driver {}
const _: [(); 200] = [(); core::mem::size_of::<fastrpc_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<fastrpc_driver>()];
const _: [(); 16] = [(); core::mem::offset_of!(fastrpc_driver, driver)];
const _: [(); 176] = [(); core::mem::offset_of!(fastrpc_driver, handle)];
const _: [(); 184] = [(); core::mem::offset_of!(fastrpc_driver, probe)];
const _: [(); 192] = [(); core::mem::offset_of!(fastrpc_driver, callback)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fdtable {
    pub max_fds: u32, // offset=0
    _pad_0: [u8; 4],
    pub fd: *mut *mut file, // offset=8
    _pad_1: [u8; 40],
}
unsafe impl Sync for fdtable {}
const _: [(); 56] = [(); core::mem::size_of::<fdtable>()];
const _: [(); 8] = [(); core::mem::align_of::<fdtable>()];
const _: [(); 0] = [(); core::mem::offset_of!(fdtable, max_fds)];
const _: [(); 8] = [(); core::mem::offset_of!(fdtable, fd)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 4],
    pub f_mode: u32, // offset=4
    pub f_op: *const file_operations, // offset=8
    _pad_1: [u8; 8],
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_2: [u8; 144],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 4] = [(); core::mem::offset_of!(file, f_mode)];
const _: [(); 8] = [(); core::mem::offset_of!(file, f_op)];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 32],
    pub poll: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>, // offset=72
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    _pad_2: [u8; 8],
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
const _: [(); 72] = [(); core::mem::offset_of!(file_operations, poll)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];

// kernel-abi | clang sizeof=704 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct files_struct {
    _pad_0: [u8; 32],
    pub fdt: *mut fdtable, // offset=32
    _pad_1: [u8; 664],
}
unsafe impl Sync for files_struct {}
const _: [(); 704] = [(); core::mem::size_of::<files_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<files_struct>()];
const _: [(); 32] = [(); core::mem::offset_of!(files_struct, fdt)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct firmware {
    _pad_0: [u8; 24],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];

// kernel-abi | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gh_rm_notif_vm_status_payload {
    pub vmid: u16, // offset=0
    _pad_0: [u8; 2],
    pub vm_status: u8, // offset=4
    _pad_1: [u8; 3],
}
unsafe impl Sync for gh_rm_notif_vm_status_payload {}
const _: [(); 8] = [(); core::mem::size_of::<gh_rm_notif_vm_status_payload>()];
const _: [(); 1] = [(); core::mem::align_of::<gh_rm_notif_vm_status_payload>()];
const _: [(); 0] = [(); core::mem::offset_of!(gh_rm_notif_vm_status_payload, vmid)];
const _: [(); 4] = [(); core::mem::offset_of!(gh_rm_notif_vm_status_payload, vm_status)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_node {
    pub next: *mut hlist_node, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_node {}
const _: [(); 16] = [(); core::mem::size_of::<hlist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_node, next)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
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

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 552],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// module-local | clang sizeof=2840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inst_snapshot {
    pub session: *mut core::ffi::c_void, // offset=0
    pub smem_index: u32, // offset=8
    pub dsp_index: u32, // offset=12
    pub persist_index: u32, // offset=16
    pub smem_log: [smem_data; 64], // offset=20
    pub dsp_buf_log: [cvp_buf_data; 64], // offset=1812
    pub persist_buf_log: [cvp_buf_data; 64], // offset=2324
    _pad_0: [u8; 4],
}
unsafe impl Sync for inst_snapshot {}
const _: [(); 2840] = [(); core::mem::size_of::<inst_snapshot>()];
const _: [(); 8] = [(); core::mem::align_of::<inst_snapshot>()];
const _: [(); 0] = [(); core::mem::offset_of!(inst_snapshot, session)];
const _: [(); 8] = [(); core::mem::offset_of!(inst_snapshot, smem_index)];
const _: [(); 12] = [(); core::mem::offset_of!(inst_snapshot, dsp_index)];
const _: [(); 16] = [(); core::mem::offset_of!(inst_snapshot, persist_index)];
const _: [(); 20] = [(); core::mem::offset_of!(inst_snapshot, smem_log)];
const _: [(); 1812] = [(); core::mem::offset_of!(inst_snapshot, dsp_buf_log)];
const _: [(); 2324] = [(); core::mem::offset_of!(inst_snapshot, persist_buf_log)];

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
    pub is_iomem: bool, // offset=8
    _pad_0: [u8; 7],
}
unsafe impl Sync for iosys_map {}
const _: [(); 16] = [(); core::mem::size_of::<iosys_map>()];
const _: [(); 8] = [(); core::mem::align_of::<iosys_map>()];
const _: [(); 0] = [(); core::mem::offset_of!(iosys_map, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(iosys_map, is_iomem)];

// module-local | clang sizeof=2232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iris_hfi_device {
    pub sess_head: list_head, // offset=0
    pub version: u32, // offset=16
    pub intr_status: u32, // offset=20
    pub clk_freq: u32, // offset=24
    pub last_packet_type: u32, // offset=28
    pub error: u32, // offset=32
    _pad_0: [u8; 4],
    pub clk_bitrate: u64, // offset=40
    pub scaled_rate: u64, // offset=48
    pub bus_vote: msm_cvp_gov_data, // offset=56
    pub power_enabled: bool, // offset=72
    pub reg_dumped: bool, // offset=73
    _pad_1: [u8; 6],
    pub lock: mutex, // offset=80
    pub callback: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>, // offset=104
    pub iface_q_table: cvp_mem_addr, // offset=112
    pub dsp_iface_q_table: cvp_mem_addr, // offset=264
    pub qdss: cvp_mem_addr, // offset=416
    pub sfr: cvp_mem_addr, // offset=568
    pub mem_addr: cvp_mem_addr, // offset=720
    pub iface_queues: [cvp_iface_q_info; 3], // offset=872
    pub dsp_iface_queues: [cvp_iface_q_info; 3], // offset=1376
    pub cvp_hal_data: *mut cvp_hal_data, // offset=1880
    pub cvp_workq: *mut workqueue_struct, // offset=1888
    pub iris_pm_workq: *mut workqueue_struct, // offset=1896
    pub spur_count: i32, // offset=1904
    pub reg_count: i32, // offset=1908
    pub resources: iris_resources, // offset=1912
    _pad_2: [u8; 4],
    pub res: *mut msm_cvp_platform_resources, // offset=1920
    pub mmrm_desc: mmrm_client_desc, // offset=1928
    pub mmrm_cvp: *mut mmrm_client, // offset=2112
    pub state: u32, // offset=2120
    _pad_3: [u8; 4],
    pub pkt_ops: *mut cvp_hfi_packetization_ops, // offset=2128
    pub packetization_type: u32, // offset=2136
    _pad_4: [u8; 4],
    pub response_pkt: *mut msm_cvp_cb_info, // offset=2144
    pub raw_packet: *mut u8, // offset=2152
    pub qos: pm_qos_request, // offset=2160
    pub skip_pc_count: u32, // offset=2208
    _pad_5: [u8; 4],
    pub sys_init_capabilities: *mut msm_cvp_capability, // offset=2216
    pub hal_ops: *mut cvp_hal_ops, // offset=2224
}
unsafe impl Sync for iris_hfi_device {}
const _: [(); 2232] = [(); core::mem::size_of::<iris_hfi_device>()];
const _: [(); 8] = [(); core::mem::align_of::<iris_hfi_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(iris_hfi_device, sess_head)];
const _: [(); 16] = [(); core::mem::offset_of!(iris_hfi_device, version)];
const _: [(); 20] = [(); core::mem::offset_of!(iris_hfi_device, intr_status)];
const _: [(); 24] = [(); core::mem::offset_of!(iris_hfi_device, clk_freq)];
const _: [(); 28] = [(); core::mem::offset_of!(iris_hfi_device, last_packet_type)];
const _: [(); 32] = [(); core::mem::offset_of!(iris_hfi_device, error)];
const _: [(); 40] = [(); core::mem::offset_of!(iris_hfi_device, clk_bitrate)];
const _: [(); 48] = [(); core::mem::offset_of!(iris_hfi_device, scaled_rate)];
const _: [(); 56] = [(); core::mem::offset_of!(iris_hfi_device, bus_vote)];
const _: [(); 72] = [(); core::mem::offset_of!(iris_hfi_device, power_enabled)];
const _: [(); 73] = [(); core::mem::offset_of!(iris_hfi_device, reg_dumped)];
const _: [(); 80] = [(); core::mem::offset_of!(iris_hfi_device, lock)];
const _: [(); 104] = [(); core::mem::offset_of!(iris_hfi_device, callback)];
const _: [(); 112] = [(); core::mem::offset_of!(iris_hfi_device, iface_q_table)];
const _: [(); 264] = [(); core::mem::offset_of!(iris_hfi_device, dsp_iface_q_table)];
const _: [(); 416] = [(); core::mem::offset_of!(iris_hfi_device, qdss)];
const _: [(); 568] = [(); core::mem::offset_of!(iris_hfi_device, sfr)];
const _: [(); 720] = [(); core::mem::offset_of!(iris_hfi_device, mem_addr)];
const _: [(); 872] = [(); core::mem::offset_of!(iris_hfi_device, iface_queues)];
const _: [(); 1376] = [(); core::mem::offset_of!(iris_hfi_device, dsp_iface_queues)];
const _: [(); 1880] = [(); core::mem::offset_of!(iris_hfi_device, cvp_hal_data)];
const _: [(); 1888] = [(); core::mem::offset_of!(iris_hfi_device, cvp_workq)];
const _: [(); 1896] = [(); core::mem::offset_of!(iris_hfi_device, iris_pm_workq)];
const _: [(); 1904] = [(); core::mem::offset_of!(iris_hfi_device, spur_count)];
const _: [(); 1908] = [(); core::mem::offset_of!(iris_hfi_device, reg_count)];
const _: [(); 1912] = [(); core::mem::offset_of!(iris_hfi_device, resources)];
const _: [(); 1920] = [(); core::mem::offset_of!(iris_hfi_device, res)];
const _: [(); 1928] = [(); core::mem::offset_of!(iris_hfi_device, mmrm_desc)];
const _: [(); 2112] = [(); core::mem::offset_of!(iris_hfi_device, mmrm_cvp)];
const _: [(); 2120] = [(); core::mem::offset_of!(iris_hfi_device, state)];
const _: [(); 2128] = [(); core::mem::offset_of!(iris_hfi_device, pkt_ops)];
const _: [(); 2136] = [(); core::mem::offset_of!(iris_hfi_device, packetization_type)];
const _: [(); 2144] = [(); core::mem::offset_of!(iris_hfi_device, response_pkt)];
const _: [(); 2152] = [(); core::mem::offset_of!(iris_hfi_device, raw_packet)];
const _: [(); 2160] = [(); core::mem::offset_of!(iris_hfi_device, qos)];
const _: [(); 2208] = [(); core::mem::offset_of!(iris_hfi_device, skip_pc_count)];
const _: [(); 2216] = [(); core::mem::offset_of!(iris_hfi_device, sys_init_capabilities)];
const _: [(); 2224] = [(); core::mem::offset_of!(iris_hfi_device, hal_ops)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iris_resources {
    pub fw: msm_cvp_fw, // offset=0
}
unsafe impl Sync for iris_resources {}
const _: [(); 4] = [(); core::mem::size_of::<iris_resources>()];
const _: [(); 4] = [(); core::mem::align_of::<iris_resources>()];
const _: [(); 0] = [(); core::mem::offset_of!(iris_resources, fw)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmem_cache { _opaque: [u8; 0] }
unsafe impl Sync for kmem_cache {}

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kmem_cache_args {
    pub align: u32, // offset=0
    _pad_0: [u8; 36],
}
unsafe impl Sync for kmem_cache_args {}
const _: [(); 40] = [(); core::mem::size_of::<kmem_cache_args>()];
const _: [(); 8] = [(); core::mem::align_of::<kmem_cache_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(kmem_cache_args, align)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client {
    pub client_type: u32, // offset=0
    pub client_uid: u32, // offset=4
}
unsafe impl Sync for mmrm_client {}
const _: [(); 8] = [(); core::mem::size_of::<mmrm_client>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client, client_type)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_client, client_uid)];

// kernel-abi | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_data {
    pub num_hw_blocks: u32, // offset=0
    pub flags: u32, // offset=4
    _pad_0: [u8; 12],
}
unsafe impl Sync for mmrm_client_data {}
const _: [(); 20] = [(); core::mem::size_of::<mmrm_client_data>()];
const _: [(); 4] = [(); core::mem::align_of::<mmrm_client_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_data, num_hw_blocks)];
const _: [(); 4] = [(); core::mem::offset_of!(mmrm_client_data, flags)];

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

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mmrm_client_res_value {
    pub min: u64, // offset=0
    pub cur: u64, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for mmrm_client_res_value {}
const _: [(); 24] = [(); core::mem::size_of::<mmrm_client_res_value>()];
const _: [(); 8] = [(); core::mem::align_of::<mmrm_client_res_value>()];
const _: [(); 0] = [(); core::mem::offset_of!(mmrm_client_res_value, min)];
const _: [(); 8] = [(); core::mem::offset_of!(mmrm_client_res_value, cur)];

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

// module-local | clang sizeof=732 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_capability {
    pub reserved: [u32; 183], // offset=0
}
unsafe impl Sync for msm_cvp_capability {}
const _: [(); 732] = [(); core::mem::size_of::<msm_cvp_capability>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_capability>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_capability, reserved)];

// module-local | clang sizeof=760 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_cb_cmd_done {
    pub device_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub session_id: *mut core::ffi::c_void, // offset=8
    pub status: u32, // offset=16
    pub size: u32, // offset=20
    pub data: __anon_rec_fa49bdbc90ee, // offset=24
}
unsafe impl Sync for msm_cvp_cb_cmd_done {}
const _: [(); 760] = [(); core::mem::size_of::<msm_cvp_cb_cmd_done>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_cb_cmd_done>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_cb_cmd_done, device_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_cb_cmd_done, session_id)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_cb_cmd_done, status)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_cvp_cb_cmd_done, size)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_cb_cmd_done, data)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_cb_data_done {
    pub device_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub session_id: *mut core::ffi::c_void, // offset=8
    pub status: u32, // offset=16
    pub size: u32, // offset=20
    pub client_data: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_cvp_cb_data_done {}
const _: [(); 32] = [(); core::mem::size_of::<msm_cvp_cb_data_done>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_cb_data_done>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_cb_data_done, device_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_cb_data_done, session_id)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_cb_data_done, status)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_cvp_cb_data_done, size)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_cb_data_done, client_data)];

// module-local | clang sizeof=768 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_cb_info {
    pub response_type: u32, // offset=0
    _pad_0: [u8; 4],
    pub response: __anon_rec_932c6bc3df50, // offset=8
}
unsafe impl Sync for msm_cvp_cb_info {}
const _: [(); 768] = [(); core::mem::size_of::<msm_cvp_cb_info>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_cb_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_cb_info, response_type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_cb_info, response)];

// module-local | clang sizeof=132 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_common_data {
    pub key: [u8; 128], // offset=0
    pub value: i32, // offset=128
}
unsafe impl Sync for msm_cvp_common_data {}
const _: [(); 132] = [(); core::mem::size_of::<msm_cvp_common_data>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_common_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_common_data, key)];
const _: [(); 128] = [(); core::mem::offset_of!(msm_cvp_common_data, value)];

// module-local | clang sizeof=48904 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_core {
    pub lock: mutex, // offset=0
    pub clk_lock: mutex, // offset=24
    pub dev_num: u32, // offset=48
    _pad_0: [u8; 4],
    pub cdev: cdev, // offset=56
    pub class: *mut class, // offset=160
    pub dev: *mut device, // offset=168
    pub dev_ops: *mut cvp_hfi_ops, // offset=176
    pub platform_data: *mut msm_cvp_platform_data, // offset=184
    pub synx_ftbl: *mut msm_cvp_synx_ops, // offset=192
    pub instances: list_head, // offset=200
    pub debugfs_root: *mut dentry, // offset=216
    pub state: u32, // offset=224
    _pad_1: [u8; 4],
    pub completions: [completion; 9], // offset=232
    pub hfi_type: u32, // offset=520
    _pad_2: [u8; 4],
    pub resources: msm_cvp_platform_resources, // offset=528
    pub capabilities: *mut msm_cvp_capability, // offset=1000
    pub fw_unload_work: delayed_work, // offset=1008
    pub ssr_work: work_struct, // offset=1096
    pub ssr_type: u32, // offset=1128
    pub soc_version: u32, // offset=1132
    pub smmu_fault_count: u32, // offset=1136
    pub last_fault_addr: u32, // offset=1140
    pub ssr_count: u32, // offset=1144
    pub smem_leak_count: u32, // offset=1148
    pub trigger_ssr: bool, // offset=1152
    _pad_3: [u8; 7],
    pub curr_freq: u64, // offset=1160
    pub orig_core_sum: u64, // offset=1168
    pub bw_sum: u64, // offset=1176
    pub kernel_trans_id: atomic64_t, // offset=1184
    pub log: cvp_debug_log, // offset=1192
    pub sess_idr: idr, // offset=48856
    pub idr_mtx: mutex, // offset=48880
}
unsafe impl Sync for msm_cvp_core {}
const _: [(); 48904] = [(); core::mem::size_of::<msm_cvp_core>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_core, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_core, clk_lock)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_cvp_core, dev_num)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_cvp_core, cdev)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_cvp_core, class)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_cvp_core, dev)];
const _: [(); 176] = [(); core::mem::offset_of!(msm_cvp_core, dev_ops)];
const _: [(); 184] = [(); core::mem::offset_of!(msm_cvp_core, platform_data)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_cvp_core, synx_ftbl)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_cvp_core, instances)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_cvp_core, debugfs_root)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_cvp_core, state)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_cvp_core, completions)];
const _: [(); 520] = [(); core::mem::offset_of!(msm_cvp_core, hfi_type)];
const _: [(); 528] = [(); core::mem::offset_of!(msm_cvp_core, resources)];
const _: [(); 1000] = [(); core::mem::offset_of!(msm_cvp_core, capabilities)];
const _: [(); 1008] = [(); core::mem::offset_of!(msm_cvp_core, fw_unload_work)];
const _: [(); 1096] = [(); core::mem::offset_of!(msm_cvp_core, ssr_work)];
const _: [(); 1128] = [(); core::mem::offset_of!(msm_cvp_core, ssr_type)];
const _: [(); 1132] = [(); core::mem::offset_of!(msm_cvp_core, soc_version)];
const _: [(); 1136] = [(); core::mem::offset_of!(msm_cvp_core, smmu_fault_count)];
const _: [(); 1140] = [(); core::mem::offset_of!(msm_cvp_core, last_fault_addr)];
const _: [(); 1144] = [(); core::mem::offset_of!(msm_cvp_core, ssr_count)];
const _: [(); 1148] = [(); core::mem::offset_of!(msm_cvp_core, smem_leak_count)];
const _: [(); 1152] = [(); core::mem::offset_of!(msm_cvp_core, trigger_ssr)];
const _: [(); 1160] = [(); core::mem::offset_of!(msm_cvp_core, curr_freq)];
const _: [(); 1168] = [(); core::mem::offset_of!(msm_cvp_core, orig_core_sum)];
const _: [(); 1176] = [(); core::mem::offset_of!(msm_cvp_core, bw_sum)];
const _: [(); 1184] = [(); core::mem::offset_of!(msm_cvp_core, kernel_trans_id)];
const _: [(); 1192] = [(); core::mem::offset_of!(msm_cvp_core, log)];
const _: [(); 48856] = [(); core::mem::offset_of!(msm_cvp_core, sess_idr)];
const _: [(); 48880] = [(); core::mem::offset_of!(msm_cvp_core, idr_mtx)];

// module-local | clang sizeof=428 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_debug {
    pub pdata: [cvp_profile_data; 5], // offset=0
    pub profile: i32, // offset=420
    pub samples: i32, // offset=424
}
unsafe impl Sync for msm_cvp_debug {}
const _: [(); 428] = [(); core::mem::size_of::<msm_cvp_debug>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_debug>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_debug, pdata)];
const _: [(); 420] = [(); core::mem::offset_of!(msm_cvp_debug, profile)];
const _: [(); 424] = [(); core::mem::offset_of!(msm_cvp_debug, samples)];

// module-local | clang sizeof=240 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_drv {
    pub lock: mutex, // offset=0
    pub cvp_core: *mut msm_cvp_core, // offset=24
    pub debugfs_root: *mut dentry, // offset=32
    pub thermal_level: i32, // offset=40
    pub sku_version: u32, // offset=44
    pub msg_cache: cvp_kmem_cache, // offset=48
    pub frame_cache: cvp_kmem_cache, // offset=64
    pub buf_cache: cvp_kmem_cache, // offset=80
    pub smem_cache: cvp_kmem_cache, // offset=96
    pub fw_version: [u8; 128], // offset=112
}
unsafe impl Sync for msm_cvp_drv {}
const _: [(); 240] = [(); core::mem::size_of::<msm_cvp_drv>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_drv>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_drv, lock)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_drv, cvp_core)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_drv, debugfs_root)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cvp_drv, thermal_level)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_cvp_drv, sku_version)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_cvp_drv, msg_cache)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_cvp_drv, frame_cache)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_cvp_drv, buf_cache)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_cvp_drv, smem_cache)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_cvp_drv, fw_version)];

// module-local | clang sizeof=2600 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_frame {
    pub list: list_head, // offset=0
    pub bufs: [cvp_internal_buf; 40], // offset=16
    pub nr: u32, // offset=2576
    _pad_0: [u8; 4],
    pub ktid: u64, // offset=2584
    pub pkt_type: u32, // offset=2592
    _pad_1: [u8; 4],
}
unsafe impl Sync for msm_cvp_frame {}
const _: [(); 2600] = [(); core::mem::size_of::<msm_cvp_frame>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_frame>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_frame, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_frame, bufs)];
const _: [(); 2576] = [(); core::mem::offset_of!(msm_cvp_frame, nr)];
const _: [(); 2584] = [(); core::mem::offset_of!(msm_cvp_frame, ktid)];
const _: [(); 2592] = [(); core::mem::offset_of!(msm_cvp_frame, pkt_type)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_fw {
    pub cookie: i32, // offset=0
}
unsafe impl Sync for msm_cvp_fw {}
const _: [(); 4] = [(); core::mem::size_of::<msm_cvp_fw>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_fw>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_fw, cookie)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_gov_data {
    pub data: *mut cvp_bus_vote_data, // offset=0
    pub data_count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for msm_cvp_gov_data {}
const _: [(); 16] = [(); core::mem::size_of::<msm_cvp_gov_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_gov_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_gov_data, data)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_gov_data, data_count)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_hfi_defs {
    pub size: u32, // offset=0
    pub r#type: u32, // offset=4
    pub is_config_pkt: bool, // offset=8
    pub checksum_enabled: bool, // offset=9
    _pad_0: [u8; 2],
    pub resp: u32, // offset=12
    pub name: [u8; 24], // offset=16
    pub force_kernel_fence: bool, // offset=40
    _pad_1: [u8; 3],
}
unsafe impl Sync for msm_cvp_hfi_defs {}
const _: [(); 44] = [(); core::mem::size_of::<msm_cvp_hfi_defs>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_hfi_defs>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, size)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, is_config_pkt)];
const _: [(); 9] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, checksum_enabled)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, resp)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, name)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cvp_hfi_defs, force_kernel_fence)];

// module-local | clang sizeof=18888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_inst {
    pub list: list_head, // offset=0
    pub dsp_list: list_head, // offset=16
    pub sync_lock: mutex, // offset=32
    pub lock: mutex, // offset=56
    pub core: *mut msm_cvp_core, // offset=80
    pub session_type: u32, // offset=88
    pub dsp_handle: u32, // offset=92
    pub task: *mut task_struct, // offset=96
    pub smem_count: atomic_t, // offset=104
    _pad_0: [u8; 4],
    pub session_queue: cvp_session_queue, // offset=112
    pub session_queue_fence: cvp_session_queue, // offset=168
    pub event_handler: cvp_session_event, // offset=224
    pub session: *mut core::ffi::c_void, // offset=256
    pub sess_id: u32, // offset=264
    pub state: u32, // offset=268
    pub freqs: msm_cvp_list, // offset=272
    pub persistbufs: msm_cvp_list, // offset=312
    pub dma_cache: cvp_dmamap_cache, // offset=352
    pub cvpdspbufs: msm_cvp_list, // offset=904
    pub cvpwnccbufs: msm_cvp_list, // offset=944
    pub frames: msm_cvp_list, // offset=984
    pub last_frame: cvp_frame_bufs, // offset=1024
    pub unused_dsp_bufs: cvp_frame_bufs, // offset=6160
    pub unused_wncc_bufs: cvp_frame_bufs, // offset=11296
    pub cvpwnccbufs_num: u32, // offset=16432
    _pad_1: [u8; 4],
    pub cvpwnccbufs_table: *mut msm_cvp_wncc_buffer, // offset=16440
    pub completions: [completion; 20], // offset=16448
    pub debugfs_root: *mut dentry, // offset=17088
    pub debug: msm_cvp_debug, // offset=17096
    _pad_2: [u8; 4],
    pub clk_data: cvp_clock_data, // offset=17528
    pub flags: u32, // offset=17600
    pub capability: msm_cvp_capability, // offset=17604
    pub kref: kref, // offset=18336
    pub prop: cvp_session_prop, // offset=18340
    pub hfi_error_code: u32, // offset=18760
    pub prev_hfi_error_code: u32, // offset=18764
    pub session_error_code: u32, // offset=18768
    _pad_3: [u8; 4],
    pub synx_session_id: *mut synx_session, // offset=18776
    pub fence_cmd_queue: cvp_fence_queue, // offset=18784
    pub proc_name: [u8; 16], // offset=18872
}
unsafe impl Sync for msm_cvp_inst {}
const _: [(); 18888] = [(); core::mem::size_of::<msm_cvp_inst>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_inst>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_inst, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_inst, dsp_list)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_inst, sync_lock)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_cvp_inst, lock)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_cvp_inst, core)];
const _: [(); 88] = [(); core::mem::offset_of!(msm_cvp_inst, session_type)];
const _: [(); 92] = [(); core::mem::offset_of!(msm_cvp_inst, dsp_handle)];
const _: [(); 96] = [(); core::mem::offset_of!(msm_cvp_inst, task)];
const _: [(); 104] = [(); core::mem::offset_of!(msm_cvp_inst, smem_count)];
const _: [(); 112] = [(); core::mem::offset_of!(msm_cvp_inst, session_queue)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_cvp_inst, session_queue_fence)];
const _: [(); 224] = [(); core::mem::offset_of!(msm_cvp_inst, event_handler)];
const _: [(); 256] = [(); core::mem::offset_of!(msm_cvp_inst, session)];
const _: [(); 264] = [(); core::mem::offset_of!(msm_cvp_inst, sess_id)];
const _: [(); 268] = [(); core::mem::offset_of!(msm_cvp_inst, state)];
const _: [(); 272] = [(); core::mem::offset_of!(msm_cvp_inst, freqs)];
const _: [(); 312] = [(); core::mem::offset_of!(msm_cvp_inst, persistbufs)];
const _: [(); 352] = [(); core::mem::offset_of!(msm_cvp_inst, dma_cache)];
const _: [(); 904] = [(); core::mem::offset_of!(msm_cvp_inst, cvpdspbufs)];
const _: [(); 944] = [(); core::mem::offset_of!(msm_cvp_inst, cvpwnccbufs)];
const _: [(); 984] = [(); core::mem::offset_of!(msm_cvp_inst, frames)];
const _: [(); 1024] = [(); core::mem::offset_of!(msm_cvp_inst, last_frame)];
const _: [(); 6160] = [(); core::mem::offset_of!(msm_cvp_inst, unused_dsp_bufs)];
const _: [(); 11296] = [(); core::mem::offset_of!(msm_cvp_inst, unused_wncc_bufs)];
const _: [(); 16432] = [(); core::mem::offset_of!(msm_cvp_inst, cvpwnccbufs_num)];
const _: [(); 16440] = [(); core::mem::offset_of!(msm_cvp_inst, cvpwnccbufs_table)];
const _: [(); 16448] = [(); core::mem::offset_of!(msm_cvp_inst, completions)];
const _: [(); 17088] = [(); core::mem::offset_of!(msm_cvp_inst, debugfs_root)];
const _: [(); 17096] = [(); core::mem::offset_of!(msm_cvp_inst, debug)];
const _: [(); 17528] = [(); core::mem::offset_of!(msm_cvp_inst, clk_data)];
const _: [(); 17600] = [(); core::mem::offset_of!(msm_cvp_inst, flags)];
const _: [(); 17604] = [(); core::mem::offset_of!(msm_cvp_inst, capability)];
const _: [(); 18336] = [(); core::mem::offset_of!(msm_cvp_inst, kref)];
const _: [(); 18340] = [(); core::mem::offset_of!(msm_cvp_inst, prop)];
const _: [(); 18760] = [(); core::mem::offset_of!(msm_cvp_inst, hfi_error_code)];
const _: [(); 18764] = [(); core::mem::offset_of!(msm_cvp_inst, prev_hfi_error_code)];
const _: [(); 18768] = [(); core::mem::offset_of!(msm_cvp_inst, session_error_code)];
const _: [(); 18776] = [(); core::mem::offset_of!(msm_cvp_inst, synx_session_id)];
const _: [(); 18784] = [(); core::mem::offset_of!(msm_cvp_inst, fence_cmd_queue)];
const _: [(); 18872] = [(); core::mem::offset_of!(msm_cvp_inst, proc_name)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_list {
    pub list: list_head, // offset=0
    pub lock: mutex, // offset=16
}
unsafe impl Sync for msm_cvp_list {}
const _: [(); 40] = [(); core::mem::size_of::<msm_cvp_list>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_list, lock)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_mem_cdsp {
    pub dev: *mut device, // offset=0
}
unsafe impl Sync for msm_cvp_mem_cdsp {}
const _: [(); 8] = [(); core::mem::size_of::<msm_cvp_mem_cdsp>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_mem_cdsp>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_mem_cdsp, dev)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_platform_data {
    pub common_data: *mut msm_cvp_common_data, // offset=0
    pub common_data_length: u32, // offset=8
    pub sku_version: u32, // offset=12
    pub vpu_ver: u32, // offset=16
    pub vm_id: u32, // offset=20
    pub ubwc_config: *mut msm_cvp_ubwc_config_data, // offset=24
    pub noc_qos: *mut msm_cvp_qos_setting, // offset=32
}
unsafe impl Sync for msm_cvp_platform_data {}
const _: [(); 40] = [(); core::mem::size_of::<msm_cvp_platform_data>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_platform_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_platform_data, common_data)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_platform_data, common_data_length)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_cvp_platform_data, sku_version)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_platform_data, vpu_ver)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_cvp_platform_data, vm_id)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_platform_data, ubwc_config)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_platform_data, noc_qos)];

// module-local | clang sizeof=472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_platform_resources {
    pub firmware_base: u64, // offset=0
    pub register_base: u64, // offset=8
    pub ipcc_reg_base: u64, // offset=16
    pub gcc_reg_base: u64, // offset=24
    pub register_size: u32, // offset=32
    pub ipcc_reg_size: u32, // offset=36
    pub gcc_reg_size: u32, // offset=40
    pub ipcc_reg_base_iova: u32, // offset=44
    pub reg_mappings: cvp_fw_reg_mappings, // offset=48
    pub irq: u32, // offset=144
    pub irq_wd: u32, // offset=148
    pub sku_version: u32, // offset=152
    _pad_0: [u8; 4],
    pub allowed_clks_tbl: *mut allowed_clock_rates_table, // offset=160
    pub allowed_clks_tbl_size: u32, // offset=168
    _pad_1: [u8; 4],
    pub clock_freq_tbl: clock_freq_table, // offset=176
    pub sys_cache_present: bool, // offset=192
    pub sys_cache_res_set: bool, // offset=193
    _pad_2: [u8; 6],
    pub subcache_set: subcache_set, // offset=200
    pub reg_set: reg_set, // offset=216
    pub qdss_addr_set: addr_set, // offset=232
    pub max_ssr_allowed: u32, // offset=248
    _pad_3: [u8; 4],
    pub pdev: *mut platform_device, // offset=256
    pub regulator_set: regulator_set, // offset=264
    pub clock_set: clock_set, // offset=280
    pub bus_set: bus_set, // offset=296
    pub reset_set: reset_set, // offset=312
    pub use_non_secure_pil: bool, // offset=328
    pub sw_power_collapsible: bool, // offset=329
    pub dsp_enabled: bool, // offset=330
    _pad_4: [u8; 5],
    pub context_banks: list_head, // offset=336
    pub thermal_mitigable: bool, // offset=352
    _pad_5: [u8; 7],
    pub fw_name: *const u8, // offset=360
    pub hfi_version: *const u8, // offset=368
    pub debug_timeout: bool, // offset=376
    _pad_6: [u8; 7],
    pub pm_qos: cvp_pm_qos, // offset=384
    pub max_inst_count: u32, // offset=416
    pub max_secure_inst_count: u32, // offset=420
    pub msm_cvp_hw_rsp_timeout: i32, // offset=424
    pub msm_cvp_dsp_rsp_timeout: i32, // offset=428
    pub msm_cvp_pwr_collapse_delay: u32, // offset=432
    pub non_fatal_pagefaults: bool, // offset=436
    pub fatal_ssr: bool, // offset=437
    _pad_7: [u8; 2],
    pub mem_cdsp: msm_cvp_mem_cdsp, // offset=440
    pub vpu_ver: u32, // offset=448
    pub fw_cycles: u32, // offset=452
    pub ubwc_config: *mut msm_cvp_ubwc_config_data, // offset=456
    pub rcg_vnoc_clk_en_low: u32, // offset=464
    _pad_8: [u8; 4],
}
unsafe impl Sync for msm_cvp_platform_resources {}
const _: [(); 472] = [(); core::mem::size_of::<msm_cvp_platform_resources>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_platform_resources>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_platform_resources, firmware_base)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_platform_resources, register_base)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_platform_resources, ipcc_reg_base)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_platform_resources, gcc_reg_base)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_platform_resources, register_size)];
const _: [(); 36] = [(); core::mem::offset_of!(msm_cvp_platform_resources, ipcc_reg_size)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cvp_platform_resources, gcc_reg_size)];
const _: [(); 44] = [(); core::mem::offset_of!(msm_cvp_platform_resources, ipcc_reg_base_iova)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_cvp_platform_resources, reg_mappings)];
const _: [(); 144] = [(); core::mem::offset_of!(msm_cvp_platform_resources, irq)];
const _: [(); 148] = [(); core::mem::offset_of!(msm_cvp_platform_resources, irq_wd)];
const _: [(); 152] = [(); core::mem::offset_of!(msm_cvp_platform_resources, sku_version)];
const _: [(); 160] = [(); core::mem::offset_of!(msm_cvp_platform_resources, allowed_clks_tbl)];
const _: [(); 168] = [(); core::mem::offset_of!(msm_cvp_platform_resources, allowed_clks_tbl_size)];
const _: [(); 176] = [(); core::mem::offset_of!(msm_cvp_platform_resources, clock_freq_tbl)];
const _: [(); 192] = [(); core::mem::offset_of!(msm_cvp_platform_resources, sys_cache_present)];
const _: [(); 193] = [(); core::mem::offset_of!(msm_cvp_platform_resources, sys_cache_res_set)];
const _: [(); 200] = [(); core::mem::offset_of!(msm_cvp_platform_resources, subcache_set)];
const _: [(); 216] = [(); core::mem::offset_of!(msm_cvp_platform_resources, reg_set)];
const _: [(); 232] = [(); core::mem::offset_of!(msm_cvp_platform_resources, qdss_addr_set)];
const _: [(); 248] = [(); core::mem::offset_of!(msm_cvp_platform_resources, max_ssr_allowed)];
const _: [(); 256] = [(); core::mem::offset_of!(msm_cvp_platform_resources, pdev)];
const _: [(); 264] = [(); core::mem::offset_of!(msm_cvp_platform_resources, regulator_set)];
const _: [(); 280] = [(); core::mem::offset_of!(msm_cvp_platform_resources, clock_set)];
const _: [(); 296] = [(); core::mem::offset_of!(msm_cvp_platform_resources, bus_set)];
const _: [(); 312] = [(); core::mem::offset_of!(msm_cvp_platform_resources, reset_set)];
const _: [(); 328] = [(); core::mem::offset_of!(msm_cvp_platform_resources, use_non_secure_pil)];
const _: [(); 329] = [(); core::mem::offset_of!(msm_cvp_platform_resources, sw_power_collapsible)];
const _: [(); 330] = [(); core::mem::offset_of!(msm_cvp_platform_resources, dsp_enabled)];
const _: [(); 336] = [(); core::mem::offset_of!(msm_cvp_platform_resources, context_banks)];
const _: [(); 352] = [(); core::mem::offset_of!(msm_cvp_platform_resources, thermal_mitigable)];
const _: [(); 360] = [(); core::mem::offset_of!(msm_cvp_platform_resources, fw_name)];
const _: [(); 368] = [(); core::mem::offset_of!(msm_cvp_platform_resources, hfi_version)];
const _: [(); 376] = [(); core::mem::offset_of!(msm_cvp_platform_resources, debug_timeout)];
const _: [(); 384] = [(); core::mem::offset_of!(msm_cvp_platform_resources, pm_qos)];
const _: [(); 416] = [(); core::mem::offset_of!(msm_cvp_platform_resources, max_inst_count)];
const _: [(); 420] = [(); core::mem::offset_of!(msm_cvp_platform_resources, max_secure_inst_count)];
const _: [(); 424] = [(); core::mem::offset_of!(msm_cvp_platform_resources, msm_cvp_hw_rsp_timeout)];
const _: [(); 428] = [(); core::mem::offset_of!(msm_cvp_platform_resources, msm_cvp_dsp_rsp_timeout)];
const _: [(); 432] = [(); core::mem::offset_of!(msm_cvp_platform_resources, msm_cvp_pwr_collapse_delay)];
const _: [(); 436] = [(); core::mem::offset_of!(msm_cvp_platform_resources, non_fatal_pagefaults)];
const _: [(); 437] = [(); core::mem::offset_of!(msm_cvp_platform_resources, fatal_ssr)];
const _: [(); 440] = [(); core::mem::offset_of!(msm_cvp_platform_resources, mem_cdsp)];
const _: [(); 448] = [(); core::mem::offset_of!(msm_cvp_platform_resources, vpu_ver)];
const _: [(); 452] = [(); core::mem::offset_of!(msm_cvp_platform_resources, fw_cycles)];
const _: [(); 456] = [(); core::mem::offset_of!(msm_cvp_platform_resources, ubwc_config)];
const _: [(); 464] = [(); core::mem::offset_of!(msm_cvp_platform_resources, rcg_vnoc_clk_en_low)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_qos_setting {
    pub axi_qos: u32, // offset=0
    pub prioritylut_low: u32, // offset=4
    pub prioritylut_high: u32, // offset=8
    pub urgency_low: u32, // offset=12
    pub urgency_low_ro: u32, // offset=16
    pub dangerlut_low: u32, // offset=20
    pub safelut_low: u32, // offset=24
}
unsafe impl Sync for msm_cvp_qos_setting {}
const _: [(); 28] = [(); core::mem::size_of::<msm_cvp_qos_setting>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_qos_setting>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_qos_setting, axi_qos)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_cvp_qos_setting, prioritylut_low)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_qos_setting, prioritylut_high)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_cvp_qos_setting, urgency_low)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_qos_setting, urgency_low_ro)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_cvp_qos_setting, dangerlut_low)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_qos_setting, safelut_low)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_smem {
    pub list: list_head, // offset=0
    pub refcount: atomic_t, // offset=16
    _pad_0: [u8; 4],
    pub dma_buf: *mut dma_buf, // offset=24
    pub kvaddr: *mut core::ffi::c_void, // offset=32
    pub device_addr: u32, // offset=40
    _pad_1: [u8; 4],
    pub dma_handle: u64, // offset=48
    pub size: u32, // offset=56
    pub bitmap_index: u32, // offset=60
    pub flags: u32, // offset=64
    pub pkt_type: u32, // offset=68
    pub buf_idx: u32, // offset=72
    pub fd: u32, // offset=76
    pub mapping_info: cvp_dma_mapping_info, // offset=80
}
unsafe impl Sync for msm_cvp_smem {}
const _: [(); 128] = [(); core::mem::size_of::<msm_cvp_smem>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_smem>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_smem, list)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_smem, refcount)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_smem, dma_buf)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_smem, kvaddr)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cvp_smem, device_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_cvp_smem, dma_handle)];
const _: [(); 56] = [(); core::mem::offset_of!(msm_cvp_smem, size)];
const _: [(); 60] = [(); core::mem::offset_of!(msm_cvp_smem, bitmap_index)];
const _: [(); 64] = [(); core::mem::offset_of!(msm_cvp_smem, flags)];
const _: [(); 68] = [(); core::mem::offset_of!(msm_cvp_smem, pkt_type)];
const _: [(); 72] = [(); core::mem::offset_of!(msm_cvp_smem, buf_idx)];
const _: [(); 76] = [(); core::mem::offset_of!(msm_cvp_smem, fd)];
const _: [(); 80] = [(); core::mem::offset_of!(msm_cvp_smem, mapping_info)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_synx_ops {
    pub cvp_sess_init_synx: Option<unsafe extern "C" fn(*mut msm_cvp_inst) -> i32>, // offset=0
    pub cvp_sess_deinit_synx: Option<unsafe extern "C" fn(*mut msm_cvp_inst) -> i32>, // offset=8
    pub cvp_release_synx: Option<unsafe extern "C" fn(*mut msm_cvp_inst, *mut cvp_fence_command) -> i32>, // offset=16
    pub cvp_import_synx: Option<unsafe extern "C" fn(*mut msm_cvp_inst, *mut cvp_fence_command, *mut u32) -> i32>, // offset=24
    pub cvp_synx_ops: Option<unsafe extern "C" fn(*mut msm_cvp_inst, u32, *mut cvp_fence_command, *mut u32) -> i32>, // offset=32
    pub cvp_cancel_synx: Option<unsafe extern "C" fn(*mut msm_cvp_inst, u32, *mut cvp_fence_command, i32) -> i32>, // offset=40
    pub cvp_dump_fence_queue: Option<unsafe extern "C" fn(*mut msm_cvp_inst)>, // offset=48
}
unsafe impl Sync for msm_cvp_synx_ops {}
const _: [(); 56] = [(); core::mem::size_of::<msm_cvp_synx_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_synx_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_sess_init_synx)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_sess_deinit_synx)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_release_synx)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_import_synx)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_synx_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_cancel_synx)];
const _: [(); 48] = [(); core::mem::offset_of!(msm_cvp_synx_ops, cvp_dump_fence_queue)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_ubwc_config_data {
    pub override_bit_info: __anon_rec_6e0a0e50222e, // offset=0
    pub max_channels: u32, // offset=4
    pub mal_length: u32, // offset=8
    pub highest_bank_bit: u32, // offset=12
    pub bank_swzl_level: u32, // offset=16
    pub bank_spreading: u32, // offset=20
}
unsafe impl Sync for msm_cvp_ubwc_config_data {}
const _: [(); 24] = [(); core::mem::size_of::<msm_cvp_ubwc_config_data>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_ubwc_config_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, override_bit_info)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, max_channels)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, mal_length)];
const _: [(); 12] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, highest_bank_bit)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, bank_swzl_level)];
const _: [(); 20] = [(); core::mem::offset_of!(msm_cvp_ubwc_config_data, bank_spreading)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_vm_manager {
    pub vm_state: u32, // offset=0
    pub vm_id: u32, // offset=4
    pub msgq_drv: *mut cvp_msgq_drv, // offset=8
    pub vm_rm: *mut cvp_vm_resource, // offset=16
    pub vm_ops: *mut msm_cvp_vm_ops, // offset=24
}
unsafe impl Sync for msm_cvp_vm_manager {}
const _: [(); 32] = [(); core::mem::size_of::<msm_cvp_vm_manager>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_vm_manager>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_vm_manager, vm_state)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_cvp_vm_manager, vm_id)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_vm_manager, msgq_drv)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_cvp_vm_manager, vm_rm)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_cvp_vm_manager, vm_ops)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_vm_ops {
    pub vm_start: Option<unsafe extern "C" fn(*mut msm_cvp_core) -> i32>, // offset=0
    pub vm_init_reg_and_irq: Option<unsafe extern "C" fn(*mut iris_hfi_device, *mut msm_cvp_platform_resources) -> i32>, // offset=8
}
unsafe impl Sync for msm_cvp_vm_ops {}
const _: [(); 16] = [(); core::mem::size_of::<msm_cvp_vm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_cvp_vm_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_vm_ops, vm_start)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_vm_ops, vm_init_reg_and_irq)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_cvp_wncc_buffer {
    pub fd: u32, // offset=0
    pub iova: u32, // offset=4
    pub size: u32, // offset=8
}
unsafe impl Sync for msm_cvp_wncc_buffer {}
const _: [(); 12] = [(); core::mem::size_of::<msm_cvp_wncc_buffer>()];
const _: [(); 4] = [(); core::mem::align_of::<msm_cvp_wncc_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_cvp_wncc_buffer, fd)];
const _: [(); 4] = [(); core::mem::offset_of!(msm_cvp_wncc_buffer, iova)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_cvp_wncc_buffer, size)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];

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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pid {
    _pad_0: [u8; 128],
}
unsafe impl Sync for pid {}
const _: [(); 128] = [(); core::mem::size_of::<pid>()];
const _: [(); 8] = [(); core::mem::align_of::<pid>()];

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

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pm_qos_request {
    _pad_0: [u8; 48],
}
unsafe impl Sync for pm_qos_request {}
const _: [(); 48] = [(); core::mem::size_of::<pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<pm_qos_request>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct poll_table_struct {
    _pad_0: [u8; 16],
}
unsafe impl Sync for poll_table_struct {}
const _: [(); 16] = [(); core::mem::size_of::<poll_table_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<poll_table_struct>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct property {
    pub name: *mut u8, // offset=0
    _pad_0: [u8; 16],
    pub next: *mut property, // offset=24
    _pad_1: [u8; 72],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];
const _: [(); 0] = [(); core::mem::offset_of!(property, name)];
const _: [(); 24] = [(); core::mem::offset_of!(property, next)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_scm_vmperm {
    pub vmid: i32, // offset=0
    pub perm: i32, // offset=4
}
unsafe impl Sync for qcom_scm_vmperm {}
const _: [(); 8] = [(); core::mem::size_of::<qcom_scm_vmperm>()];
const _: [(); 4] = [(); core::mem::align_of::<qcom_scm_vmperm>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcom_scm_vmperm, vmid)];
const _: [(); 4] = [(); core::mem::offset_of!(qcom_scm_vmperm, perm)];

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

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_set {
    pub reg_tbl: *mut reg_value_pair, // offset=0
    pub count: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for reg_set {}
const _: [(); 16] = [(); core::mem::size_of::<reg_set>()];
const _: [(); 8] = [(); core::mem::align_of::<reg_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_set, reg_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(reg_set, count)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_value_pair {
    pub reg: u32, // offset=0
    pub value: u32, // offset=4
}
unsafe impl Sync for reg_value_pair {}
const _: [(); 8] = [(); core::mem::size_of::<reg_value_pair>()];
const _: [(); 4] = [(); core::mem::align_of::<reg_value_pair>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_value_pair, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(reg_value_pair, value)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_info {
    pub regulator: *mut regulator, // offset=0
    pub has_hw_power_collapse: bool, // offset=8
    _pad_0: [u8; 7],
    pub name: *mut u8, // offset=16
}
unsafe impl Sync for regulator_info {}
const _: [(); 24] = [(); core::mem::size_of::<regulator_info>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_info, regulator)];
const _: [(); 8] = [(); core::mem::offset_of!(regulator_info, has_hw_power_collapse)];
const _: [(); 16] = [(); core::mem::offset_of!(regulator_info, name)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator_set {
    pub regulator_tbl: *mut regulator_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for regulator_set {}
const _: [(); 16] = [(); core::mem::size_of::<regulator_set>()];
const _: [(); 8] = [(); core::mem::align_of::<regulator_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(regulator_set, regulator_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(regulator_set, count)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_control { _opaque: [u8; 0] }
unsafe impl Sync for reset_control {}

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_info {
    pub rst: *mut reset_control, // offset=0
    pub required_stage: u32, // offset=8
    pub state: u32, // offset=12
    pub name: *const u8, // offset=16
}
unsafe impl Sync for reset_info {}
const _: [(); 24] = [(); core::mem::size_of::<reset_info>()];
const _: [(); 8] = [(); core::mem::align_of::<reset_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(reset_info, rst)];
const _: [(); 8] = [(); core::mem::offset_of!(reset_info, required_stage)];
const _: [(); 12] = [(); core::mem::offset_of!(reset_info, state)];
const _: [(); 16] = [(); core::mem::offset_of!(reset_info, name)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_set {
    pub reset_tbl: *mut reset_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for reset_set {}
const _: [(); 16] = [(); core::mem::size_of::<reset_set>()];
const _: [(); 8] = [(); core::mem::align_of::<reset_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(reset_set, reset_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(reset_set, count)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    pub end: u64, // offset=8
    _pad_0: [u8; 48],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];
const _: [(); 8] = [(); core::mem::offset_of!(resource, end)];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_device {
    pub dev: device, // offset=0
    _pad_0: [u8; 48],
    pub ept: *mut rpmsg_endpoint, // offset=872
    _pad_1: [u8; 16],
}
unsafe impl Sync for rpmsg_device {}
const _: [(); 896] = [(); core::mem::size_of::<rpmsg_device>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device, dev)];
const _: [(); 872] = [(); core::mem::offset_of!(rpmsg_device, ept)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rpmsg_device_id {
    pub name: [u8; 32], // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for rpmsg_device_id {}
const _: [(); 40] = [(); core::mem::size_of::<rpmsg_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_device_id, name)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmsg_driver {
    pub drv: device_driver, // offset=0
    pub id_table: *const rpmsg_device_id, // offset=152
    pub probe: Option<unsafe extern "C" fn(*mut rpmsg_device) -> i32>, // offset=160
    pub remove: Option<unsafe extern "C" fn(*mut rpmsg_device)>, // offset=168
    pub callback: Option<unsafe extern "C" fn(*mut rpmsg_device, *mut core::ffi::c_void, i32, *mut core::ffi::c_void, u32) -> i32>, // offset=176
    _pad_0: [u8; 8],
}
unsafe impl Sync for rpmsg_driver {}
const _: [(); 192] = [(); core::mem::size_of::<rpmsg_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmsg_driver, drv)];
const _: [(); 152] = [(); core::mem::offset_of!(rpmsg_driver, id_table)];
const _: [(); 160] = [(); core::mem::offset_of!(rpmsg_driver, probe)];
const _: [(); 168] = [(); core::mem::offset_of!(rpmsg_driver, remove)];
const _: [(); 176] = [(); core::mem::offset_of!(rpmsg_driver, callback)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rpmsg_endpoint {
    _pad_0: [u8; 80],
}
unsafe impl Sync for rpmsg_endpoint {}
const _: [(); 80] = [(); core::mem::size_of::<rpmsg_endpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmsg_endpoint>()];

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

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct smem_data {
    pub size: u32, // offset=0
    pub flags: u32, // offset=4
    pub device_addr: u32, // offset=8
    pub bitmap_index: u32, // offset=12
    pub refcount: u32, // offset=16
    pub pkt_type: u32, // offset=20
    pub buf_idx: u32, // offset=24
}
unsafe impl Sync for smem_data {}
const _: [(); 28] = [(); core::mem::size_of::<smem_data>()];
const _: [(); 4] = [(); core::mem::align_of::<smem_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(smem_data, size)];
const _: [(); 4] = [(); core::mem::offset_of!(smem_data, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(smem_data, device_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(smem_data, bitmap_index)];
const _: [(); 16] = [(); core::mem::offset_of!(smem_data, refcount)];
const _: [(); 20] = [(); core::mem::offset_of!(smem_data, pkt_type)];
const _: [(); 24] = [(); core::mem::offset_of!(smem_data, buf_idx)];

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

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct subcache_info {
    pub name: *const u8, // offset=0
    pub isactive: bool, // offset=8
    pub isset: bool, // offset=9
    _pad_0: [u8; 6],
    pub subcache: *mut llcc_slice_desc, // offset=16
}
unsafe impl Sync for subcache_info {}
const _: [(); 24] = [(); core::mem::size_of::<subcache_info>()];
const _: [(); 8] = [(); core::mem::align_of::<subcache_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(subcache_info, name)];
const _: [(); 8] = [(); core::mem::offset_of!(subcache_info, isactive)];
const _: [(); 9] = [(); core::mem::offset_of!(subcache_info, isset)];
const _: [(); 16] = [(); core::mem::offset_of!(subcache_info, subcache)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct subcache_set {
    pub subcache_tbl: *mut subcache_info, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for subcache_set {}
const _: [(); 16] = [(); core::mem::size_of::<subcache_set>()];
const _: [(); 8] = [(); core::mem::align_of::<subcache_set>()];
const _: [(); 0] = [(); core::mem::offset_of!(subcache_set, subcache_tbl)];
const _: [(); 8] = [(); core::mem::offset_of!(subcache_set, count)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_indv_params {
    pub new_h_synx: *mut u32, // offset=0
    pub flags: u32, // offset=8
    _pad_0: [u8; 4],
    pub fence: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for synx_import_indv_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_import_indv_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_indv_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_indv_params, new_h_synx)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_indv_params, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_import_indv_params, fence)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub indv: synx_import_indv_params, // offset=8
    _pad_1: [u8; 16],
}
unsafe impl Sync for synx_import_params {}
const _: [(); 48] = [(); core::mem::size_of::<synx_import_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_params, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_params, indv)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_initialization_params {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 8],
    pub id: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for synx_initialization_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_initialization_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_initialization_params, name)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_initialization_params, id)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_session {
    _pad_0: [u8; 24],
}
unsafe impl Sync for synx_session {}
const _: [(); 24] = [(); core::mem::size_of::<synx_session>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_session>()];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 1344],
    pub pid: i32, // offset=1344
    pub tgid: i32, // offset=1348
    _pad_1: [u8; 464],
    pub comm: [u8; 16], // offset=1816
    _pad_2: [u8; 24],
    pub files: *mut files_struct, // offset=1856
    _pad_3: [u8; 2104],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1348] = [(); core::mem::offset_of!(task_struct, tgid)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];
const _: [(); 1856] = [(); core::mem::offset_of!(task_struct, files)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    pub entry: hlist_node, // offset=0
    _pad_0: [u8; 8],
    pub function: Option<unsafe extern "C" fn(*mut timer_list)>, // offset=24
    pub flags: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(timer_list, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(timer_list, function)];
const _: [(); 32] = [(); core::mem::offset_of!(timer_list, flags)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wncc_oob_buf {
    pub bitmap_idx: u32, // offset=0
    _pad_0: [u8; 4],
    pub buf: *mut eva_kmd_oob_wncc, // offset=8
}
unsafe impl Sync for wncc_oob_buf {}
const _: [(); 16] = [(); core::mem::size_of::<wncc_oob_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<wncc_oob_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(wncc_oob_buf, bitmap_idx)];
const _: [(); 8] = [(); core::mem::offset_of!(wncc_oob_buf, buf)];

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

