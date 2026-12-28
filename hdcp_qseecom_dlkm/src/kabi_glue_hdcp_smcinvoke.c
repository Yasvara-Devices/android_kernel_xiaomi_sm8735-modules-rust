/* Auto-generated per-TU Layer-2 Kernel ABI C glue: hdcp_qseecom_dlkm::hdcp_smcinvoke */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/smcinvoke_object.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/linux/IClientEnv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/uid/CAppClient.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/uid/CAppLoader.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/interface/IAppClient.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/interface/IAppController.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/interface/IAppLoader.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/include/smci/interface/IOpener.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/hdcp/hdcp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/hdcp/hdcp_smcinvoke.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/hdcp/hdcp1.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/hdcp/hdcp1_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/securemsm-kernel/hdcp/hdcp2p2.h"

int32_t __kabi_wrap_hdcp_qseecom_dlkm_IAppController_getAppObject(struct Object __kf_p0, struct Object * __kf_p1) {
    return (IAppController_getAppObject)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_IAppLoader_loadFromBuffer(struct Object __kf_p0, const void * __kf_p1, size_t __kf_p2, struct Object * __kf_p3) {
    return (IAppLoader_loadFromBuffer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_IClientEnv_open(struct Object __kf_p0, uint32_t __kf_p1, struct Object * __kf_p2) {
    return (IClientEnv_open)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_hdcp_qseecom_dlkm_Object_replace(struct Object * __kf_p0, struct Object __kf_p1) {
    (Object_replace)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_hdcp_qseecom_dlkm__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_hdcp_qseecom_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp1_ops_notify_topology_change(struct Object __kf_p0) {
    return (hdcp1_ops_notify_topology_change)(__kf_p0);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp1_set_encryption(struct Object __kf_p0, uint32_t __kf_p1) {
    return (hdcp1_set_encryption)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp1_set_key(struct Object __kf_p0, void * __kf_p1, size_t __kf_p2, size_t * __kf_p3) {
    return (hdcp1_set_key)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp1_verify(struct Object __kf_p0, uint32_t __kf_p1) {
    return (hdcp1_verify)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_deinit(struct Object __kf_p0) {
    return (hdcp2p2_deinit)(__kf_p0);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_force_encryption(struct Object __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (hdcp2p2_force_encryption)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_init(struct Object __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    return (hdcp2p2_init)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_query_stream_type(struct Object __kf_p0, uint32_t __kf_p1, void * __kf_p2, size_t __kf_p3, size_t * __kf_p4, uint32_t * __kf_p5) {
    return (hdcp2p2_query_stream_type)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_rcvd_msg(struct Object __kf_p0, const void * __kf_p1, size_t __kf_p2, uint32_t __kf_p3, void * __kf_p4, size_t __kf_p5, size_t * __kf_p6, uint32_t * __kf_p7, uint32_t * __kf_p8, uint32_t * __kf_p9) {
    return (hdcp2p2_rcvd_msg)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8, __kf_p9);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_send_timeout(struct Object __kf_p0, uint32_t __kf_p1, void * __kf_p2, size_t __kf_p3, size_t * __kf_p4, uint32_t * __kf_p5) {
    return (hdcp2p2_send_timeout)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_close_stream(struct Object __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (hdcp2p2_session_close_stream)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_deinit(struct Object __kf_p0, uint32_t __kf_p1) {
    return (hdcp2p2_session_deinit)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_init(struct Object __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    return (hdcp2p2_session_init)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_session_open_stream(struct Object __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, uint32_t * __kf_p5) {
    return (hdcp2p2_session_open_stream)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_set_hw_key(struct Object __kf_p0, uint32_t __kf_p1) {
    return (hdcp2p2_set_hw_key)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_start_auth(struct Object __kf_p0, uint32_t __kf_p1, void * __kf_p2, size_t __kf_p3, size_t * __kf_p4, uint32_t * __kf_p5, uint32_t * __kf_p6, uint32_t * __kf_p7) {
    return (hdcp2p2_start_auth)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_tx_deinit(struct Object __kf_p0, uint32_t __kf_p1) {
    return (hdcp2p2_tx_deinit)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_tx_init(struct Object __kf_p0, uint32_t __kf_p1, uint32_t * __kf_p2) {
    return (hdcp2p2_tx_init)(__kf_p0, __kf_p1, __kf_p2);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_verify_key(struct Object __kf_p0) {
    return (hdcp2p2_verify_key)(__kf_p0);
}

int32_t __kabi_wrap_hdcp_qseecom_dlkm_hdcp2p2_version(struct Object __kf_p0, uint32_t * __kf_p1) {
    return (hdcp2p2_version)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_hdcp_qseecom_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

/* TU hdcp_smcinvoke | 27 static-inline wrappers | 0 asm helpers | tracepoints=false */
